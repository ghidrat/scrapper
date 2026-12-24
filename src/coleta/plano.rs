use super::busca::{busca, consulta};
use super::guild::{fase, guild};
use super::lateral::novidade;
use super::{alvo, erro, evento, grande, sabe};
use crate::discord::txt;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

pub(super) const caiu: &str = "WebSocket desconectado.";

const pausa: f64 = 30.0;
const maxpausa: f64 = 600.0;
const folga: f64 = 0.1;
const maxespera: f64 = 35.0;
const tentativas: u8 = 2;
const maxquedas: u8 = 3;

pub struct coleta {
    pub sabe: sabe,
    pub(super) guilds: Vec<guild>,
    pub(super) buscas: HashMap<String, busca>,
    pub(super) repetir: VecDeque<consulta>,
    pub(super) volta: Option<Instant>,
    pub(super) fechar: Vec<usize>,
    lugar: HashMap<String, usize>,
    eventos: Sender<(usize, evento)>,
    quedas: u8,
    cortes: u8,
}

impl coleta {
    pub fn new(alvos: Vec<alvo>, sabe: sabe, eventos: Sender<(usize, evento)>) -> Self {
        let mut coleta = Self {
            sabe,
            lugar: alvos
                .iter()
                .enumerate()
                .map(|(i, alvo)| (alvo.gid.clone(), i))
                .collect(),
            guilds: alvos.into_iter().map(guild::new).collect(),
            buscas: HashMap::new(),
            repetir: VecDeque::new(),
            volta: None,
            fechar: Vec::new(),
            eventos,
            quedas: 0,
            cortes: 0,
        };
        for i in 0..coleta.guilds.len() {
            coleta.abre(i);
        }
        coleta
    }

    pub fn avanca(&mut self, agora: Instant) {
        for i in 0..self.guilds.len() {
            let guild = &self.guilds[i];
            match &guild.fase {
                fase::completa
                    if guild
                        .completa
                        .as_ref()
                        .is_some_and(|lista| lista.acabou(agora)) =>
                {
                    self.larga_completa(i, agora);
                }
                fase::lateral(_) => self.avanca_lateral(i, agora),
                _ => {}
            }
        }
        self.fecha_mudas(agora);
        for i in 0..self.guilds.len() {
            self.resolve(i);
        }
        self.admite(agora);
    }

    pub fn proximo(&mut self, agora: Instant) -> Option<Value> {
        self.pede_completa(agora)
            .or_else(|| self.pede_lateral(agora))
            .or_else(|| self.pede_busca(agora))
    }

    pub fn acabou(&self) -> bool {
        self.guilds.iter().all(|guild| guild.pronta) && self.fechar.is_empty()
    }

    pub fn fecha(&mut self, agora: Instant) -> Vec<Value> {
        for i in 0..self.guilds.len() {
            self.fecha_lateral(i);
        }
        let mut pedidos = Vec::new();
        while !self.fechar.is_empty() {
            pedidos.push(self.assina(&[], agora));
        }
        pedidos
    }

    pub fn falha_todas(&mut self, erro: &erro) {
        self.fechar.clear();
        for i in 0..self.guilds.len() {
            self.falha(i, erro.clone());
        }
    }

    pub fn novidade(&mut self, mut dados: Value, agora: Instant) {
        let Some(i) = self.lugar(&dados) else { return };
        let mut novo = novidade::le(&mut dados);
        self.poe(i, std::mem::take(&mut novo.membros));
        let fase::lateral(lista) = &mut self.guilds[i].fase else {
            return;
        };
        if !novo.blocos.is_empty() {
            if lista.avulsa {
                self.sabe.avulsa = true;
            } else {
                self.sabe.grupo = true;
            }
        }
        lista.anota(novo, agora);
        self.avanca_lateral(i, agora);
    }

    pub fn parte(&mut self, mut dados: Value, agora: Instant) {
        let Some(i) = self.lugar(&dados) else { return };
        let membros = match dados["members"].take() {
            Value::Array(membros) => membros,
            _ => Vec::new(),
        };
        let nonce = txt(&dados, "nonce");
        let num = dados["chunk_index"].as_u64().unwrap_or(0);
        let qtd = dados["chunk_count"].as_u64().unwrap_or(1);
        let tam = membros.len();
        self.poe(i, membros);

        let guild = &mut self.guilds[i];
        if let Some(completa) = guild.completa.as_mut().filter(|lista| lista.nonce == nonce) {
            completa.ouvida = Some(agora);
            completa.partes.insert(num);
            if completa.partes.len() as u64 >= qtd {
                self.termina(i, "gateway-chunk");
            }
        } else if let Some(busca) = self.buscas.get_mut(nonce) {
            busca.anota(i, tam, agora);
            if let Some(varre) = &mut guild.varre {
                varre.ouvida = true;
            }
            if num + 1 >= qtd && busca.completa() {
                self.fecha_busca(nonce);
            }
        }
    }

    pub fn freio(&mut self, dados: &Value, agora: Instant) {
        let nonce = txt(&dados["meta"], "nonce");
        let segs = dados["retry_after"]
            .as_f64()
            .unwrap_or(pausa)
            .clamp(0.0, maxpausa);
        let volta = agora + Duration::from_secs_f64(segs + folga);
        let recusada = |guild: &guild| {
            guild
                .completa
                .as_ref()
                .is_some_and(|lista| lista.nonce == nonce)
        };
        if let Some(i) = self.guilds.iter().position(recusada) {
            let guild = &mut self.guilds[i];
            guild.completa = None;
            if segs <= maxespera && guild.voltas < tentativas {
                guild.voltas += 1;
                guild.volta = Some(volta);
            }
            if matches!(guild.fase, fase::completa) {
                self.larga_completa(i, agora);
            }
        } else if self.buscas.contains_key(nonce) {
            self.volta = Some(volta);
            self.refaz(nonce);
        }
    }

    pub fn queda(&mut self) {
        self.fechar.clear();
        self.quedas += 1;
        let mudou = self.quedas > 1 && self.sabe.recua();
        self.refaz_listas(mudou);
        self.refaz_buscas(mudou);
    }

    pub(super) fn manda(&self, i: usize, ev: evento) {
        let _ = self.eventos.send((i, ev));
    }

    fn lugar(&self, dados: &Value) -> Option<usize> {
        self.lugar.get(dados["guild_id"].as_str()?).copied()
    }

    fn abre(&mut self, i: usize) {
        let guild = &mut self.guilds[i];
        let alvo = &mut guild.alvo;
        let buscar = !alvo.completa && alvo.membros > grande;
        let cega = alvo.cega;
        let dono = alvo.dono.take();
        let sabidos = std::mem::take(&mut alvo.sabidos);
        if let Some(dono) = dono {
            self.manda(i, evento::dono(dono));
        }
        self.poe(i, sabidos);
        if cega {
            self.guilds[i].pronta = true;
            self.manda(i, evento::cega);
        } else if buscar {
            self.varrer(i);
        }
    }

    fn poe(&mut self, i: usize, mut membros: Vec<Value>) {
        let guild = &mut self.guilds[i];
        if guild.pronta {
            return;
        }
        membros.retain(|membro| match membro["user"]["id"].as_str() {
            Some(id) if !guild.vistos.contains(id) => guild.vistos.insert(id.to_string()),
            _ => false,
        });
        if !membros.is_empty() {
            self.manda(i, evento::membros(membros));
        }
    }

    fn refaz_listas(&mut self, mudou: bool) {
        let caidas: Vec<usize> = (0..self.guilds.len())
            .filter(|&i| self.guilds[i].pedindo())
            .collect();
        let unica = caidas.len() == 1 && self.buscas.is_empty();
        for i in caidas {
            let guild = &mut self.guilds[i];
            let presa = guild.quedas > 0 && guild.vistos.len() == guild.antes;
            guild.quedas += 1;
            guild.antes = guild.vistos.len();
            guild.completa = None;
            guild.fase = fase::espera;
            guild.sozinha = true;
            let perdida = presa || guild.quedas > maxquedas;
            if unica && perdida && !mudou {
                self.falha(i, caiu.into());
            }
        }
    }

    fn refaz_buscas(&mut self, mudou: bool) {
        if !self.buscas.is_empty() {
            self.cortes += 1;
            let nonces: Vec<String> = self.buscas.keys().cloned().collect();
            for nonce in nonces {
                self.refaz(&nonce);
            }
        }
        if self.cortes > 1 && !mudou {
            self.desiste();
        }
    }
}
