use super::membros::leitura;
use super::todas;
use crate::app::tela;
use crate::discord::{junta, txt};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

const lote: usize = 2_000;
const minimo: u64 = 120;
const porms: u64 = 200;

#[derive(Default)]
pub struct lista {
    pub id: String,
    pub status: String,
    pub membros: Vec<Value>,
    lugar: HashMap<String, usize>,
    enviados: usize,
    mudaram: BTreeSet<usize>,
    campos: Vec<Value>,
}

#[derive(Serialize)]
struct pacote<'a> {
    #[serde(rename = "type")]
    tipo: &'a str,
    gid: &'a str,
    membros: &'a [Value],
}

impl lista {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            ..Self::default()
        }
    }

    pub fn global(&self) -> bool {
        self.id == todas
    }

    pub fn tem(&self, uid: &str) -> bool {
        self.lugar.contains_key(uid)
    }

    pub fn membro(&mut self, uid: &str) -> Option<&mut Value> {
        self.membros.get_mut(*self.lugar.get(uid)?)
    }

    pub fn poe(&mut self, membro: Value) {
        self.lugar
            .insert(txt(&membro, "id").to_string(), self.membros.len());
        self.membros.push(membro);
    }

    pub fn poe_guild(&mut self, uid: &str, guild: &leitura) {
        let Some(&pos) = self.lugar.get(uid) else {
            return;
        };
        let membro = &mut self.membros[pos];
        let nova = membro["guild_ids"]
            .as_array()
            .is_some_and(|ids| ids.iter().all(|id| *id != guild.id));
        if !nova {
            return;
        }
        for (chave, v) in [("guild_ids", &guild.id), ("guilds", &guild.nome)] {
            if let Some(lista) = membro[chave].as_array_mut() {
                lista.push(json!(v));
            }
        }
        if pos < self.enviados {
            self.mudaram.insert(pos);
        }
    }

    pub fn poe_perfil(&mut self, uid: &str, campos: &Value) {
        let Some(&pos) = self.lugar.get(uid) else {
            return;
        };
        junta(&mut self.membros[pos], campos);
        if pos < self.enviados {
            self.campos.push(campos.clone());
        }
    }

    pub fn guild_de<'a>(&'a self, membro: &'a Value) -> &'a str {
        if self.global() {
            membro["guild_ids"][0].as_str().unwrap_or("")
        } else {
            &self.id
        }
    }

    pub fn tem_campos(&self) -> bool {
        !self.campos.is_empty()
    }

    pub fn estreia(&self) -> bool {
        self.enviados == 0 && !self.membros.is_empty()
    }

    pub fn intervalo(&self) -> Duration {
        Duration::from_millis(minimo + self.membros.len() as u64 / porms)
    }

    pub fn envia(&mut self, tela: &tela) {
        let parte = |membros: &[Value]| {
            tela.manda(&pacote {
                tipo: "membros",
                gid: &self.id,
                membros,
            });
        };
        let mudaram: Vec<Value> = std::mem::take(&mut self.mudaram)
            .into_iter()
            .map(|pos| &self.membros[pos])
            .map(|membro| json!({ "id": membro["id"], "guild_ids": membro["guild_ids"], "guilds": membro["guilds"] }))
            .collect();
        mudaram.chunks(lote).for_each(parte);
        self.membros[self.enviados..].chunks(lote).for_each(parte);
        self.enviados = self.membros.len();
        if self.tem_campos() {
            let campos = std::mem::take(&mut self.campos);
            tela.manda(&json!({ "type": "campos", "gid": self.id, "campos": campos }));
        }
    }
}
