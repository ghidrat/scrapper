use super::ordem;
use crate::discord::op::{self, nonce};
use serde_json::{json, Value};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

const maximo: usize = 100;
const espera: Duration = Duration::from_millis(2_500);
const prazo: Duration = Duration::from_secs(15);

pub enum alvo {
    id(String),
    nome(String),
}

#[derive(Clone)]
pub struct achador {
    ordens: Sender<ordem>,
}

impl achador {
    pub(super) fn new(ordens: Sender<ordem>) -> Self {
        Self { ordens }
    }

    pub fn acha(&self, gid: &str, alvo: alvo) -> Vec<Value> {
        let (volta, resp) = mpsc::channel();
        if self
            .ordens
            .send(ordem::busca(busca::new(gid, alvo, volta)))
            .is_err()
        {
            return Vec::new();
        }
        resp.recv_timeout(prazo).unwrap_or_default()
    }
}

pub struct busca {
    nonce: String,
    pedido: Option<Value>,
    achados: Vec<Value>,
    volta: Sender<Vec<Value>>,
}

impl busca {
    fn new(gid: &str, alvo: alvo, volta: Sender<Vec<Value>>) -> Self {
        let nonce = nonce("qm");
        let mut dados =
            json!({ "guild_id": [gid], "limit": maximo, "presences": false, "nonce": nonce });
        match alvo {
            alvo::id(id) => dados["user_ids"] = json!([id]),
            alvo::nome(nome) => dados["query"] = json!(nome),
        }
        let pedido = Some(json!({ "op": op::membros, "d": dados }));
        Self {
            nonce,
            pedido,
            achados: Vec::new(),
            volta,
        }
    }

    fn termina(self) {
        let _ = self.volta.send(self.achados);
    }
}

#[derive(Default)]
pub struct buscas {
    abertas: Vec<(busca, Instant)>,
}

impl buscas {
    pub fn vazia(&self) -> bool {
        self.abertas.is_empty()
    }

    pub fn abre(&mut self, busca: busca) {
        self.abertas.push((busca, Instant::now() + espera));
    }

    pub fn proximo(&mut self) -> Option<Value> {
        self.abertas
            .iter_mut()
            .find_map(|(busca, _)| busca.pedido.take())
    }

    pub fn vence(&mut self) {
        let agora = Instant::now();
        while let Some(i) = self.abertas.iter().position(|(_, ate)| agora >= *ate) {
            self.abertas.swap_remove(i).0.termina();
        }
    }

    pub fn tem(&self, parte: &Value) -> bool {
        self.lugar(parte).is_some()
    }

    pub fn recebe(&mut self, mut parte: Value) {
        let Some(pos) = self.lugar(&parte) else {
            return;
        };
        let ultima = parte["chunk_index"].as_u64().unwrap_or(0) + 1
            >= parte["chunk_count"].as_u64().unwrap_or(1);
        if let Value::Array(membros) = parte["members"].take() {
            self.abertas[pos].0.achados.extend(membros);
        }
        if ultima {
            self.abertas.swap_remove(pos).0.termina();
        }
    }

    pub fn larga(&mut self) {
        self.abertas.clear();
    }

    fn lugar(&self, parte: &Value) -> Option<usize> {
        let nonce = parte["nonce"].as_str()?;
        self.abertas
            .iter()
            .position(|(busca, _)| busca.nonce == nonce)
    }
}
