use super::bot::le_bot;
use super::demo::le_demo;
use super::quadro::lista;
use super::reserva::le_acesso;
use super::scan::scan;
use super::{encerrada, motor, todas};
use crate::coleta::{erro, evento, eventos};
use crate::discord::guild::{pode_buscar, pode_listar};
use crate::discord::membro::membro;
use crate::discord::rest::resp;
use crate::discord::{junta, txt};
use crate::gate::canais::acesso;
use crate::gate::{fechado, gate, gerro, sinal, tarefa};
use crate::sync::{juntos, trava};
use serde_json::{json, Value};
use std::slice;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use std::time::{Duration, Instant};

const espera: Duration = Duration::from_millis(30);

pub struct leitura {
    pub id: String,
    pub nome: String,
    pub busca: bool,
    pub acesso: Option<acesso>,
    completa: bool,
    dono: Option<String>,
    fim: Option<Result<&'static str, erro>>,
}

impl leitura {
    fn tarefa(&self) -> tarefa {
        tarefa {
            gid: self.id.clone(),
            completa: self.completa,
            acesso: self.acesso.clone(),
        }
    }
}

impl motor {
    pub(super) fn sinal_lista(&self, vez: u64) -> sinal {
        let atual = self.ctx.lista.clone();
        Arc::new(move || atual.atual() != vez)
    }

    pub(super) fn sinal_scan(&self, parou: sinal, vez: u64) -> sinal {
        let atual = self.ctx.scan.clone();
        Arc::new(move || parou() || atual.atual() != vez)
    }

    pub(super) fn le_guild(&mut self, gid: &str, vez: u64) {
        let Some(parou) = self.abre(gid, vez) else {
            return;
        };
        let mut leitura = match self.guilds.iter().find(|guild| guild["id"] == gid) {
            Some(guild) => self.leitura(guild),
            None => self.leitura(&json!({ "id": gid })),
        };
        let mut scan = self.abre_scan();
        self.le(slice::from_mut(&mut leitura), &mut scan, &parou);
        let mut fim = leitura.fim.take().unwrap_or_else(|| Err(encerrada.into()));
        if self.pessoal() {
            if !self.lista.membros.is_empty() {
                fim = fim.or(Ok("gateway"));
            } else if !parou() {
                fim = self.reserva(&mut leitura, fim, &mut scan, &parou);
            }
            if fim.is_ok() && !parou() {
                self.poe_eu(&leitura, &mut scan, &parou);
            }
        }
        if parou() {
            return;
        }
        self.envia();
        match fim {
            Ok(via) => self.termina(via, &[], scan, &parou),
            Err(erro) => self.falhou(&erro.to_string()),
        }
    }

    pub(super) fn le_todas(&mut self, vez: u64) {
        let Some(parou) = self.abre(todas, vez) else {
            return;
        };
        let mut leituras: Vec<leitura> = self
            .guilds
            .iter()
            .map(|guild| self.leitura(guild))
            .filter(|leitura| !leitura.id.is_empty())
            .collect();
        let mut scan = self.abre_scan();
        self.le(&mut leituras, &mut scan, &parou);
        if parou() {
            return;
        }
        let falhas: Vec<(&str, String)> = leituras
            .iter()
            .filter_map(|leitura| {
                Some((
                    leitura.nome.as_str(),
                    leitura.fim.as_ref()?.as_ref().err()?.to_string(),
                ))
            })
            .collect();
        match falhas.first() {
            Some((nome, msg)) if self.lista.membros.is_empty() => {
                self.falhou(&format!("Nenhum servidor pôde ser lido. {nome}: {msg}"));
            }
            _ => self.termina("global", &falhas, scan, &parou),
        }
    }

    pub(super) fn poe(&mut self, leitura: &leitura, crus: &[Value], scan: &mut Option<scan>) {
        for cru in crus {
            let uid = txt(&cru["user"], "id");
            if self.lista.tem(uid) {
                self.lista.poe_guild(uid, leitura);
                continue;
            }
            let Some(mut membro) = membro(cru, &leitura.id, leitura.dono.as_deref()) else {
                continue;
            };
            if self.lista.global() {
                membro["guild_ids"] = json!([leitura.id]);
                membro["guilds"] = json!([leitura.nome]);
            }
            if let Some(scan) = scan {
                if let Some(campos) = self.ctx.cache.acha(&leitura.id, &membro) {
                    junta(&mut membro, &campos);
                    scan.tinha += 1;
                } else if membro["bot"] != true {
                    scan.pede(&membro, &leitura.id);
                }
            }
            self.lista.poe(membro);
        }
    }

    pub(super) fn envia(&mut self) {
        self.lista.envia(&self.tela);
    }

    fn abre(&mut self, id: &str, vez: u64) -> Option<sinal> {
        let parou = self.sinal_lista(vez);
        if parou() {
            return None;
        }
        self.lista = lista::new(id);
        self.manda(json!({ "type": "comecou", "gid": id }));
        Some(parou)
    }

    fn leitura(&self, guild: &Value) -> leitura {
        let dono = match &self.conta {
            Some(conta) if guild["owner"] == true => &conta["id"],
            _ => &guild["owner_id"],
        };
        leitura {
            id: txt(guild, "id").to_string(),
            nome: guild["name"].as_str().unwrap_or("Servidor").to_string(),
            busca: pode_buscar(guild),
            acesso: None,
            completa: pode_listar(guild),
            dono: dono.as_str().map(String::from),
            fim: None,
        }
    }

    fn termina(&mut self, via: &str, falhas: &[(&str, String)], scan: Option<scan>, parou: &sinal) {
        let quais: Vec<Value> = falhas
            .iter()
            .map(|(nome, msg)| json!({ "nome": nome, "msg": msg }))
            .collect();
        self.manda(json!({
            "type": "pronto",
            "gid": self.lista.id,
            "via": if self.demo { "demo" } else { via },
            "falhas": quais,
        }));
        if self.lista.membros.is_empty() {
            return;
        }
        let parou = self.sinal_scan(parou.clone(), self.ctx.scan.atual());
        if self.demo {
            let gente = (0..self.lista.membros.len())
                .filter(|&i| self.lista.membros[i]["bot"] != true)
                .collect();
            self.scan_demo(gente, &parou);
        } else if let Some(scan) = scan {
            self.segue_scan(scan, &parou);
        }
    }

    fn falhou(&self, msg: &str) {
        self.manda(json!({ "type": "falhou", "gid": self.lista.id, "msg": msg }));
    }

    fn le(&mut self, leituras: &mut [leitura], scan: &mut Option<scan>, parou: &sinal) {
        let mut restam: Vec<usize> = (0..leituras.len()).collect();
        while !restam.is_empty() && !parou() {
            match self.comeca(&restam, leituras, parou) {
                Ok(eventos) => {
                    restam = self.segue(&eventos, &restam, leituras, scan, parou);
                    self.le_acessos(&restam, leituras, parou);
                }
                Err(erro) => {
                    for i in std::mem::take(&mut restam) {
                        leituras[i].fim = Some(Err(erro.clone()));
                    }
                }
            }
        }
        if !parou() {
            self.envia();
        }
    }

    fn comeca(
        &mut self,
        restam: &[usize],
        leituras: &[leitura],
        parou: &sinal,
    ) -> Result<eventos, erro> {
        let ids = || restam.iter().map(|&i| leituras[i].id.clone()).collect();
        if self.demo {
            return Ok(le_demo(ids()));
        }
        let Some(cred) = &self.cred else {
            return Err(encerrada.into());
        };
        if cred.bot {
            return Ok(le_bot(self.api.clone(), ids(), parou.clone()));
        }
        let token = cred.auth.clone();
        let tarefas = || restam.iter().map(|&i| leituras[i].tarefa()).collect();
        let eventos = self
            .coleta(&token, tarefas(), parou)
            .or_else(|_: gerro| self.coleta(&token, tarefas(), parou));
        self.publica();
        Ok(eventos?)
    }

    fn coleta(
        &mut self,
        token: &str,
        tarefas: Vec<tarefa>,
        parou: &sinal,
    ) -> Result<eventos, gerro> {
        let abre = || gate::abre(token.to_string(), self.props.clone());
        let eventos = self
            .gate
            .get_or_insert_with(abre)
            .coleta(tarefas, parou.clone());
        if eventos.is_err() {
            self.gate = None;
        }
        eventos
    }

    fn segue(
        &mut self,
        eventos: &eventos,
        restam: &[usize],
        leituras: &mut [leitura],
        scan: &mut Option<scan>,
        parou: &sinal,
    ) -> Vec<usize> {
        let mut cegas = Vec::new();
        let mut abertas = restam.len();
        let mut ultimo = Instant::now();
        while abertas > 0 {
            let ev = eventos.recv_timeout(espera);
            if parou() {
                break;
            }
            match ev {
                Ok((pos, ev)) => {
                    let i = restam[pos];
                    abertas -= usize::from(ev.ultimo());
                    if matches!(ev, evento::cega) {
                        cegas.push(i);
                    }
                    self.aplica(ev, &mut leituras[i], scan);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    self.gate = None;
                    for i in restam.iter().filter(|i| !cegas.contains(i)) {
                        leituras[*i].fim.get_or_insert(Err(fechado.into()));
                    }
                    break;
                }
            }
            if let Some(scan) = scan {
                self.recebe(scan);
            }
            if self.lista.estreia() || ultimo.elapsed() >= self.lista.intervalo() {
                ultimo = Instant::now();
                self.mostra(leituras);
            }
        }
        cegas
    }

    fn mostra(&mut self, leituras: &[leitura]) {
        self.envia();
        if self.lista.global() {
            let prontas = leituras
                .iter()
                .filter(|leitura| leitura.fim.is_some())
                .count();
            self.status(&format!(
                "{prontas} de {} servidores prontos",
                leituras.len()
            ));
        }
    }

    fn aplica(&mut self, ev: evento, leitura: &mut leitura, scan: &mut Option<scan>) {
        match ev {
            evento::status(msg) if !self.lista.global() => self.status(msg),
            evento::status(_) | evento::cega => {}
            evento::dono(dono) => {
                trava(&self.ctx.sessao)
                    .donos
                    .insert(leitura.id.clone(), dono.clone());
                leitura.dono = Some(dono);
            }
            evento::membros(crus) => self.poe(leitura, &crus, scan),
            evento::fim { total: 0, .. } if self.lista.global() => {
                leitura.fim = Some(Err("Nenhum membro visível para esta conta.".into()));
            }
            evento::fim { via, .. } => leitura.fim = Some(Ok(via)),
            evento::falha(erro) => leitura.fim = Some(Err(erro)),
        }
    }

    fn le_acessos(&mut self, restam: &[usize], leituras: &mut [leitura], parou: &sinal) {
        if restam.is_empty() || parou() {
            return;
        }
        self.diz("Lendo os canais do servidor…");
        let ids: Vec<&str> = restam.iter().map(|&i| leituras[i].id.as_str()).collect();
        let achados = juntos(&ids, |_, id| le_acesso(&self.api, id, parou));
        for (&i, acesso) in restam.iter().zip(achados) {
            leituras[i].acesso = Some(acesso);
        }
    }

    fn poe_eu(&mut self, leitura: &leitura, scan: &mut Option<scan>, parou: &sinal) {
        let Some(conta) = &self.conta else { return };
        let id = txt(conta, "id");
        if id.is_empty() || self.lista.tem(id) {
            return;
        }
        let mut membro = json!({ "user": {}, "roles": [], "joined_at": null });
        for chave in [
            "id",
            "username",
            "global_name",
            "discriminator",
            "public_flags",
            "bot",
        ] {
            membro["user"][chave] = conta[chave].clone();
        }
        let rota = format!("/users/@me/guilds/{}/member", leitura.id);
        if let Ok(resp {
            status: 200,
            json: Some(campos),
            ..
        }) = self.api.pede("GET", &rota, None, &**parou)
        {
            junta(&mut membro, &campos);
        }
        self.poe(leitura, &[membro], scan);
    }
}
