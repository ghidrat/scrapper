use super::busca::buscas;
use super::canais::escolhe;
use super::conn::{conn, entrada, pacote, pronto};
use super::sessao::sessao;
use super::{gerro, ordem, pedido, recusado, tarefa};
use crate::coleta::{alvo, coleta, cota, evento, sabe};
use crate::discord::op;
use crate::discord::props::props;
use crate::discord::rest::dorme;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

const ocioso: Duration = Duration::from_millis(500);
const calmo: Duration = Duration::from_millis(50);
const rapido: Duration = Duration::from_millis(10);
const extra: Duration = Duration::from_millis(500);

const teto: usize = cota + 10;

const tentativas: u8 = 2;
const intervalo: Duration = Duration::from_millis(1_500);
const minimo: u64 = 500;

pub struct laco {
    token: String,
    props: props,
    caixa: Receiver<ordem>,
    fim: Arc<AtomicBool>,
    conn: Option<conn>,
    recusa: Option<gerro>,
    sessao: sessao,
    envios: VecDeque<Instant>,
    sabe: sabe,
    ativa: Option<ativa>,
    fila: VecDeque<pedido>,
    buscas: buscas,
}

struct ativa {
    pedido: pedido,
    coleta: Option<coleta>,
    falhas: u8,
}

enum volta {
    ok,
    tenta,
    desiste,
}

impl laco {
    pub fn new(token: String, props: props, caixa: Receiver<ordem>, fim: Arc<AtomicBool>) -> Self {
        Self {
            token,
            props,
            caixa,
            fim,
            conn: None,
            recusa: None,
            sessao: sessao::default(),
            envios: VecDeque::new(),
            sabe: sabe::default(),
            ativa: None,
            fila: VecDeque::new(),
            buscas: buscas::default(),
        }
    }

    pub fn roda(&mut self) {
        while !self.fim.load(Ordering::SeqCst) {
            match self.proxima() {
                Ok(Some(ordem::fim)) | Err(()) => break,
                Ok(Some(ordem)) => self.trata(ordem),
                Ok(None) => self.passo(),
            }
        }
        self.conn = None;
    }

    fn proxima(&self) -> Result<Option<ordem>, ()> {
        let parado = self.conn.is_none() && self.ativa.is_none() && self.fila.is_empty();
        if parado {
            match self.caixa.recv_timeout(ocioso) {
                Ok(ordem) => Ok(Some(ordem)),
                Err(RecvTimeoutError::Timeout) => Ok(None),
                Err(RecvTimeoutError::Disconnected) => Err(()),
            }
        } else {
            match self.caixa.try_recv() {
                Ok(ordem) => Ok(Some(ordem)),
                Err(TryRecvError::Empty) => Ok(None),
                Err(TryRecvError::Disconnected) => Err(()),
            }
        }
    }

    fn trata(&mut self, ordem: ordem) {
        match ordem {
            ordem::login { volta } => {
                let login = self.conecta().map(|()| self.sessao.login());
                let _ = volta.send(login);
            }
            ordem::coleta(pedido) => self.fila.push_back(pedido),
            ordem::busca(busca) => {
                if self.conecta().is_ok() {
                    self.buscas.abre(busca);
                }
            }
            ordem::fim => {}
        }
    }

    fn conecta(&mut self) -> Result<(), gerro> {
        let fim = self.fim.clone();
        self.liga(&|| fim.load(Ordering::SeqCst))
    }

    fn passo(&mut self) {
        let lendo = self.avanca();
        self.avanca_buscas();
        let ocupado = lendo || !self.buscas.vazia();
        let Some(conn) = &mut self.conn else { return };
        if conn.mudo() {
            return self.caiu();
        }
        conn.pulsa();
        conn.limita(if ocupado { rapido } else { calmo });
        match conn.recebe() {
            entrada::pacote(pacote) => self.despacha(pacote),
            entrada::nada => {}
            entrada::fechou(Some(recusado), motivo) => self.recusou(gerro::nega(&motivo)),
            entrada::fechou(..) | entrada::quebrou(_) => self.caiu(),
        }
    }

    fn liga(&mut self, parou: &dyn Fn() -> bool) -> Result<(), gerro> {
        if self.conn.is_some() {
            return Ok(());
        }
        if let Some(recusa) = &self.recusa {
            return Err(recusa.clone());
        }
        match self.abre(parou) {
            Ok(conn) => {
                self.conn = Some(conn);
                Ok(())
            }
            Err(erro) => {
                self.recusa = Some(erro.clone()).filter(gerro::negado);
                Err(erro)
            }
        }
    }

    fn abre(&mut self, parou: &dyn Fn() -> bool) -> Result<conn, gerro> {
        let mut conn = conn::abre(&self.props.ua)?;
        conn.ola(parou)?;
        conn.identifica(&self.token, &self.props)?;
        let sessao = &mut self.sessao;
        let dados = conn.aguarda(&pronto, parou, |conn, pacote| {
            match (pacote.op, pacote.ev.as_str()) {
                (Some(op::evento), "READY") => return Ok(Some(pacote.dados)),
                (Some(op::evento), "GUILD_CREATE") => {
                    sessao.poe_guild(&pacote.dados, &[], &HashMap::new())
                }
                (Some(op::batida), _) => conn.bate(),
                (Some(op::reconecta), _) => {
                    return Err(gerro::new("Gateway pediu reconexão (OP 7)."));
                }
                (Some(op::invalida), _) => {
                    return Err(gerro::new("Sessão inválida no Gateway (OP 9)."));
                }
                _ => {}
            }
            Ok(None)
        })?;
        self.sessao.comeca(&dados);
        if let Some(token) = self.sessao.token() {
            self.token = token.to_string();
        }
        self.espera_extra(&mut conn, parou);
        self.sessao.ordena(&dados);
        Ok(conn)
    }

    fn espera_extra(&mut self, conn: &mut conn, parou: &dyn Fn() -> bool) {
        let prazo = Instant::now() + extra;
        while Instant::now() < prazo && !parou() {
            match conn.recebe() {
                entrada::pacote(pacote {
                    op: Some(op::evento),
                    ev,
                    dados,
                }) => match ev.as_str() {
                    "READY_SUPPLEMENTAL" => return self.sessao.poe_online(&dados),
                    "GUILD_CREATE" => self.sessao.poe_guild(&dados, &[], &HashMap::new()),
                    _ => {}
                },
                entrada::pacote(_) | entrada::nada => {}
                entrada::fechou(..) | entrada::quebrou(_) => return,
            }
        }
    }

    fn despacha(&mut self, pacote { op, ev, dados }: pacote) {
        match op {
            Some(op::evento) => {}
            Some(op::batida) => {
                if let Some(conn) = &mut self.conn {
                    conn.bate();
                }
                return;
            }
            Some(op::reconecta | op::invalida) => return self.caiu(),
            _ => return,
        }
        let agora = Instant::now();
        let coleta = self.ativa.as_mut().and_then(|ativa| ativa.coleta.as_mut());
        match (ev.as_str(), coleta) {
            ("GUILD_CREATE", _) => self.sessao.poe_guild(&dados, &[], &HashMap::new()),
            ("GUILD_MEMBERS_CHUNK", _) if self.buscas.tem(&dados) => self.buscas.recebe(dados),
            ("GUILD_MEMBERS_CHUNK", Some(coleta)) => coleta.parte(dados, agora),
            ("GUILD_MEMBER_LIST_UPDATE", Some(coleta)) => coleta.novidade(dados, agora),
            ("RATE_LIMITED", Some(coleta)) => coleta.freio(&dados, agora),
            _ => {}
        }
    }

    fn caiu(&mut self) {
        self.solta();
        if let Some(coleta) = self.ativa.as_mut().and_then(|ativa| ativa.coleta.as_mut()) {
            coleta.queda();
        }
    }

    fn recusou(&mut self, recusa: gerro) {
        self.solta();
        if let Some(coleta) = self.ativa.as_mut().and_then(|ativa| ativa.coleta.as_mut()) {
            coleta.falha_todas(&recusa.clone().into());
        }
        self.recusa = Some(recusa);
    }

    fn solta(&mut self) {
        self.conn = None;
        self.buscas.larga();
    }

    fn avanca(&mut self) -> bool {
        let nova = |pedido| ativa {
            pedido,
            coleta: None,
            falhas: 0,
        };
        let Some(mut ativa) = self
            .ativa
            .take()
            .or_else(|| self.fila.pop_front().map(nova))
        else {
            return false;
        };
        if let Some(coleta) = ativa.coleta.as_ref().filter(|coleta| coleta.acabou()) {
            self.sabe = coleta.sabe;
            return true;
        }
        let (fim, parou) = (self.fim.clone(), ativa.pedido.parou.clone());
        let para = move || fim.load(Ordering::SeqCst) || parou();
        if para() {
            self.larga(ativa);
            return true;
        }
        match self.reconecta(&mut ativa, &para) {
            volta::ok => self.pede(&mut ativa),
            volta::tenta => {}
            volta::desiste => return true,
        }
        self.ativa = Some(ativa);
        true
    }

    fn larga(&mut self, ativa: ativa) {
        let Some(mut coleta) = ativa.coleta else {
            return;
        };
        self.sabe = coleta.sabe;
        for msg in coleta.fecha(Instant::now()) {
            self.envia(&msg);
        }
    }

    fn reconecta(&mut self, ativa: &mut ativa, para: &dyn Fn() -> bool) -> volta {
        if self.conn.is_some() {
            return volta::ok;
        }
        let _ = ativa
            .pedido
            .eventos
            .send((0, evento::status("Conectando ao Gateway do Discord…")));
        let erro = match self.liga(para) {
            Ok(()) => {
                ativa.falhas = 0;
                return volta::ok;
            }
            Err(_) if para() => return volta::desiste,
            Err(erro) => erro,
        };
        ativa.falhas += 1;
        if erro.negado() || ativa.falhas >= tentativas {
            self.coleta(ativa).falha_todas(&erro.into());
            return volta::desiste;
        }
        dorme(intervalo, para);
        volta::tenta
    }

    fn pede(&mut self, ativa: &mut ativa) {
        let coleta = self.coleta(ativa);
        let agora = Instant::now();
        coleta.avanca(agora);
        while self.recentes() < cota {
            let Some(msg) = coleta.proximo(agora) else {
                return;
            };
            if !self.envia(&msg) {
                self.conn = None;
                return coleta.queda();
            }
        }
    }

    fn coleta<'a>(&self, ativa: &'a mut ativa) -> &'a mut coleta {
        let pedido = &ativa.pedido;
        ativa.coleta.get_or_insert_with(|| {
            let alvos = pedido
                .tarefas
                .iter()
                .map(|tarefa| self.alvo(tarefa))
                .collect();
            coleta::new(alvos, self.sabe, pedido.eventos.clone())
        })
    }

    fn alvo(&self, tarefa: &tarefa) -> alvo {
        let guild = self.sessao.guild(&tarefa.gid).cloned().unwrap_or_default();
        let acesso = match &tarefa.acesso {
            Some(lido) => guild.acesso.ou(lido),
            None => guild.acesso,
        };
        alvo {
            gid: tarefa.gid.clone(),
            completa: tarefa.completa,
            cega: acesso.canais.is_empty() && tarefa.acesso.is_none(),
            canais: escolhe(&tarefa.gid, self.sessao.uid(), &acesso),
            membros: guild.membros as usize,
            palpite: guild.membros.max(guild.online).max(minimo) as usize + guild.grupos + 2,
            sabidos: guild.primeiros,
            dono: guild.dono,
        }
    }

    fn avanca_buscas(&mut self) {
        while self.recentes() < teto {
            let Some(pedido) = self.buscas.proximo() else {
                break;
            };
            self.envia(&pedido);
        }
        self.buscas.vence();
    }

    fn envia(&mut self, msg: &Value) -> bool {
        let foi = self
            .conn
            .as_mut()
            .is_some_and(|conn| conn.envia(msg).is_ok());
        if foi {
            self.envios.push_back(Instant::now());
        }
        foi
    }

    fn recentes(&mut self) -> usize {
        while self
            .envios
            .front()
            .is_some_and(|envio| envio.elapsed() >= Duration::from_secs(60))
        {
            self.envios.pop_front();
        }
        self.envios.len()
    }
}
