use super::guild::{completa, fase};
use super::maxguilds;
use super::plano::coleta;
use crate::discord::op::{self, nonce};
use serde_json::{json, Map, Value};
use std::time::{Duration, Instant};

const maximo: usize = 4_000;
const sobra: usize = 100;
const vazia: usize = 2;

pub(super) const carona: Duration = Duration::from_millis(40);

impl coleta {
    pub(super) fn pede_completa(&mut self, agora: Instant) -> Option<Value> {
        let i = self.guilds.iter().position(|guild| match guild.fase {
            fase::completa => guild.completa.is_none(),
            fase::volta(volta) => agora >= volta,
            _ => false,
        })?;
        let nonce = nonce("sc");
        let guild = &mut self.guilds[i];
        guild.fase = fase::completa;
        guild.completa = Some(completa::new(nonce.clone(), agora));
        Some(json!({
            "op": op::membros,
            "d": { "guild_id": [guild.alvo.gid], "query": "", "limit": 0, "presences": false, "nonce": nonce }
        }))
    }

    pub(super) fn pede_lateral(&mut self, agora: Instant) -> Option<Value> {
        let mut prontas = Vec::new();
        let mut antiga = agora;
        let mut podem = false;
        for (i, guild) in self.guilds.iter().enumerate() {
            match &guild.fase {
                fase::lateral(lista) => match lista.pronta {
                    Some(pronta) => {
                        prontas.push(i);
                        antiga = antiga.min(pronta);
                    }
                    None => podem = true,
                },
                fase::espera | fase::completa if !guild.pronta => podem = true,
                _ => {}
            }
        }
        if prontas.is_empty() {
            let so = !podem && !self.fechar.is_empty();
            return so.then(|| self.assina(&[], agora));
        }
        let vale = podem && prontas.len() < maxguilds && agora.duration_since(antiga) < carona;
        (!vale).then(|| self.assina(&prontas, agora))
    }

    pub(super) fn assina(&mut self, prontas: &[usize], agora: Instant) -> Value {
        match self.avulsa(prontas) {
            Some(i) => {
                let mut dados = self.inscreve(i, agora);
                dados["guild_id"] = json!(self.guilds[i].alvo.gid);
                json!({ "op": op::assina, "d": dados })
            }
            None => {
                let subs = self.grupo(prontas, agora);
                json!({ "op": op::assinam, "d": { "subscriptions": subs } })
            }
        }
    }

    fn avulsa(&mut self, prontas: &[usize]) -> Option<usize> {
        if self.sabe.avulsa {
            return prontas.first().copied().or_else(|| self.fechar.pop());
        }
        let so = |i: &usize| matches!(&self.guilds[*i].fase, fase::lateral(lista) if lista.avulsa);
        prontas.iter().copied().find(so)
    }

    fn grupo(&mut self, prontas: &[usize], agora: Instant) -> Map<String, Value> {
        let mut subs = Map::new();
        let mut cabe = maximo;
        let fechar = std::mem::take(&mut self.fechar);
        let abrir = prontas.iter().map(|&i| (i, true));
        for (i, abre) in abrir.chain(fechar.into_iter().map(|i| (i, false))) {
            let peso = match &self.guilds[i].fase {
                fase::lateral(lista) if abre => lista.peso(),
                _ => vazia,
            };
            let tam = peso + sobra;
            if tam > cabe && !subs.is_empty() {
                if !abre {
                    self.fechar.push(i);
                }
                continue;
            }
            cabe = cabe.saturating_sub(tam);
            let sub = self.inscreve(i, agora);
            subs.insert(self.guilds[i].alvo.gid.clone(), sub);
        }
        subs
    }

    fn inscreve(&mut self, i: usize, agora: Instant) -> Value {
        let canais = match &mut self.guilds[i].fase {
            fase::lateral(lista) => lista.faixas(agora),
            _ => Map::new(),
        };
        json!({ "typing": true, "threads": true, "activities": true, "channels": canais })
    }
}
