use super::{alvo, sabe};
use crate::discord::txt;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

pub(super) const bloco: usize = 100;
const porcanal: usize = 3;
const larga: usize = 4;
const maxlarga: usize = 75_000;
const maxvagas: usize = 150_000;
const tentativas: u8 = 2;
const primeira: Duration = Duration::from_millis(2_500);
const seguinte: Duration = Duration::from_millis(800);

pub struct lateral {
    pub avulsa: bool,
    pub inscrita: bool,
    pub pronta: Option<Instant>,
    pub enviada: Option<Instant>,
    ouvida: Option<Instant>,
    canais: Vec<String>,
    palpite: usize,
    porfaixa: usize,
    largou: bool,
    listas: HashMap<String, vagas>,
    principal: Option<String>,
    tentou: HashMap<usize, u8>,
    onda: onda,
}

#[derive(Default)]
struct onda {
    faixas: Map<String, Value>,
    blocos: Vec<usize>,
    primeiro: usize,
    extras: Vec<usize>,
}

#[derive(Default)]
struct vagas {
    tam: Option<usize>,
    blocos: HashSet<usize>,
}

pub enum passo {
    espera,
    fim,
    muda,
}

pub struct novidade {
    pub membros: Vec<Value>,
    pub blocos: Vec<usize>,
    lista: String,
    tam: Option<usize>,
}

impl vagas {
    fn tem(&self, b: usize) -> bool {
        self.blocos.contains(&b) || self.tam.is_some_and(|tam| b >= tam)
    }
}

impl lateral {
    pub fn new(alvo: &alvo, sabe: &sabe) -> Self {
        let avulsa = sabe.avulsa;
        let largas = alvo.membros < maxlarga && sabe.largas != Some(false);
        let canais = if avulsa { 1 } else { alvo.canais.len() };
        Self {
            avulsa,
            inscrita: false,
            pronta: None,
            enviada: None,
            ouvida: None,
            canais: alvo.canais.iter().take(canais).cloned().collect(),
            palpite: alvo.palpite,
            porfaixa: if largas { larga } else { 1 },
            largou: false,
            listas: HashMap::new(),
            principal: None,
            tentou: HashMap::new(),
            onda: onda::default(),
        }
    }

    pub fn planeja(&mut self, agora: Instant) -> bool {
        self.onda = self.proxima();
        for &b in &self.onda.blocos {
            *self.tentou.entry(b).or_insert(0) += 1;
        }
        self.pronta = Some(agora);
        self.enviada = None;
        self.ouvida = None;
        !self.onda.blocos.is_empty()
    }

    pub fn peso(&self) -> usize {
        serde_json::to_string(&self.onda.faixas).map_or(0, |faixas| faixas.len())
    }

    pub fn faixas(&mut self, agora: Instant) -> Map<String, Value> {
        self.pronta = None;
        self.enviada = Some(agora);
        self.inscrita = true;
        std::mem::take(&mut self.onda.faixas)
    }

    pub fn anota(&mut self, novo: novidade, agora: Instant) {
        let vagas = self.listas.entry(novo.lista.clone()).or_default();
        vagas.tam = novo.tam.or(vagas.tam);
        if novo.blocos.is_empty() {
            return;
        }
        vagas.blocos.extend(&novo.blocos);
        self.ouvida = Some(agora);
        if self.principal.is_none() && novo.blocos.contains(&0) {
            self.principal = Some(novo.lista);
        }
        if self.listas.len() > 1 && self.canais.len() > 1 {
            self.so_primeiro();
        }
    }

    pub fn confere(&self, agora: Instant) -> passo {
        let Some(enviada) = self.enviada else {
            return passo::espera;
        };
        let principal = self.principal();
        if principal.is_some_and(|principal| self.onda.blocos.iter().all(|&b| principal.tem(b))) {
            return passo::fim;
        }
        match self.ouvida {
            Some(ouvida) if agora.duration_since(ouvida) >= seguinte => passo::fim,
            None if agora.duration_since(enviada) >= primeira && principal.is_some() => passo::fim,
            None if agora.duration_since(enviada) >= primeira => passo::muda,
            _ => passo::espera,
        }
    }

    pub fn largas(&self) -> Option<bool> {
        let principal = self.principal()?;
        let mut esperados = self.onda.extras.iter();
        if esperados.clone().any(|b| principal.blocos.contains(b)) {
            Some(true)
        } else if self.largou || esperados.any(|&b| !principal.tem(b)) {
            Some(false)
        } else {
            None
        }
    }

    pub fn estreita(&mut self) {
        self.porfaixa = 1;
    }

    pub fn recua(&mut self, sabe: &sabe) -> bool {
        if self.porfaixa > 1 && sabe.largas != Some(true) {
            self.estreita();
            self.largou = true;
        } else if self.canais.len() > 1 {
            self.estreita();
            self.canais.truncate(1);
        } else if !self.avulsa && !sabe.grupo {
            self.avulsa = true;
        } else {
            return false;
        }
        self.tentou.clear();
        self.listas.clear();
        true
    }

    fn principal(&self) -> Option<&vagas> {
        self.listas.get(self.principal.as_ref()?)
    }

    fn proxima(&self) -> onda {
        let principal = self.principal();
        let tam = principal
            .and_then(|principal| principal.tam)
            .unwrap_or(self.palpite)
            .min(maxvagas);
        let tentou = |b: &usize| self.tentou.get(b).copied().unwrap_or(0);
        let falta = |b: &usize| {
            tentou(b) < tentativas && !principal.is_some_and(|principal| principal.tem(*b))
        };
        let mut faltam = (0..tam).step_by(bloco).filter(falta).peekable();
        let mut onda = onda::default();
        for canal in &self.canais {
            let mut faixas = Vec::new();
            while faixas.len() < porcanal {
                let Some(a) = faltam.next() else { break };
                onda.blocos.push(a);
                let blocos = if tentou(&a) == 0 { self.porfaixa } else { 1 };
                let mut z = a;
                while (z - a) / bloco + 1 < blocos {
                    let Some(prox) = faltam.next_if_eq(&(z + bloco)) else {
                        break;
                    };
                    z = prox;
                    onda.blocos.push(z);
                    onda.extras.push(z);
                }
                faixas.push(json!([a, if z > a { z } else { a + bloco - 1 }]));
            }
            if faixas.is_empty() {
                break;
            }
            onda.faixas.insert(canal.clone(), Value::Array(faixas));
            if onda.primeiro == 0 {
                onda.primeiro = onda.blocos.len();
            }
        }
        onda
    }

    fn so_primeiro(&mut self) {
        self.canais.truncate(1);
        self.onda.blocos.truncate(self.onda.primeiro);
        let ficam = &self.onda.blocos;
        self.onda.extras.retain(|b| ficam.contains(b));
        self.tentou.retain(|b, _| ficam.contains(b));
    }
}

impl novidade {
    pub fn le(dados: &mut Value) -> Self {
        let mut membros = Vec::new();
        let mut blocos = Vec::new();
        for op in dados
            .get_mut("ops")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            match op["op"].as_str() {
                Some("SYNC") => {
                    blocos.extend(inteiros(&op["range"]));
                    let itens = op
                        .get_mut("items")
                        .and_then(Value::as_array_mut)
                        .into_iter()
                        .flatten();
                    membros
                        .extend(itens.filter_map(|item| item.get_mut("member").map(Value::take)));
                }
                Some("INSERT" | "UPDATE") => {
                    membros.extend(op.pointer_mut("/item/member").map(Value::take));
                }
                _ => {}
            }
        }
        let linhas = |g: &Value| g["count"].as_u64().unwrap_or(0) as usize + 1;
        let tam: Option<usize> = dados["groups"]
            .as_array()
            .map(|grupos| grupos.iter().map(linhas).sum());
        Self {
            tam: tam.filter(|tam| *tam > 0 || membros.is_empty()),
            lista: txt(dados, "id").to_string(),
            membros,
            blocos,
        }
    }
}

fn inteiros(faixa: &Value) -> Vec<usize> {
    let ponta = |i: usize| faixa[i].as_u64().map(|vaga| vaga as usize);
    let Some(a) = ponta(0) else { return Vec::new() };
    let z = ponta(1).unwrap_or(a);
    let outros = (a + bloco..=z)
        .step_by(bloco)
        .filter(|b| b + bloco - 1 <= z);
    std::iter::once(a).chain(outros).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn novidades() {
        let mut dados = json!({
            "guild_id": "g1",
            "id": "everyone",
            "groups": [{ "id": "online", "count": 2 }, { "id": "offline", "count": 1 }],
            "ops": [
                { "op": "SYNC", "range": [0, 99], "items": [
                    { "group": { "id": "online", "count": 2 } },
                    { "member": { "user": { "id": "1" } } },
                    { "member": { "user": { "id": "2" } } }
                ] },
                { "op": "SYNC", "range": [100, 399], "items": [] },
                { "op": "INSERT", "index": 1, "item": { "member": { "user": { "id": "3" } } } },
                { "op": "UPDATE", "index": 0, "item": { "group": { "id": "online", "count": 3 } } },
                { "op": "INVALIDATE", "range": [100, 199] },
                { "op": "DELETE", "index": 5 }
            ]
        });
        let novo = novidade::le(&mut dados);
        assert_eq!((novo.lista.as_str(), novo.tam), ("everyone", Some(5)));
        assert_eq!(novo.blocos, [0, 100, 200, 300]);
        let ids: Vec<&str> = novo
            .membros
            .iter()
            .map(|membro| membro["user"]["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["1", "2", "3"]);
    }
}
