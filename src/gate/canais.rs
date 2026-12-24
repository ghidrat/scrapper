use crate::discord::guild::{admin, bits, ver};
use serde_json::Value;
use std::collections::HashMap;

const texto: u64 = 0;
const voz: u64 = 2;
const anuncio: u64 = 5;
const forum: u64 = 15;
const nenhum: u64 = 255;

const porcargo: u64 = 0;
const porconta: u64 = 1;

const maxcanais: usize = 5;

#[derive(Clone, Debug)]
struct regra {
    id: String,
    tipo: u64,
    libera: u64,
    nega: u64,
}

#[derive(Clone, Debug)]
pub struct canal {
    pub id: String,
    tipo: u64,
    ordem: i64,
    regras: Vec<regra>,
}

#[derive(Clone, Debug, Default)]
pub struct acesso {
    pub canais: Vec<canal>,
    pub cargos: HashMap<String, u64>,
    pub meus: Vec<String>,
}

impl regra {
    fn le(regra: &Value) -> Option<Self> {
        Some(Self {
            id: regra["id"].as_str()?.to_string(),
            tipo: regra["type"].as_u64().unwrap_or(porcargo),
            libera: bits(&regra["allow"]),
            nega: bits(&regra["deny"]),
        })
    }

    fn aplica(&self, tem: u64) -> u64 {
        tem & !self.nega | self.libera
    }
}

impl canal {
    pub fn le(canal: &Value) -> Option<Self> {
        let regras = canal["permission_overwrites"]
            .as_array()
            .into_iter()
            .flatten();
        Some(Self {
            id: canal["id"].as_str()?.to_string(),
            tipo: canal["type"].as_u64().unwrap_or(nenhum),
            ordem: canal["position"].as_i64().unwrap_or(0),
            regras: regras.filter_map(regra::le).collect(),
        })
    }

    pub fn escrito(&self) -> bool {
        matches!(self.tipo, texto | anuncio)
    }

    fn listavel(&self) -> bool {
        self.escrito() || matches!(self.tipo, voz | forum)
    }
}

impl acesso {
    pub fn ou(self, outro: &Self) -> Self {
        Self {
            canais: if self.canais.is_empty() {
                outro.canais.clone()
            } else {
                self.canais
            },
            cargos: if self.cargos.is_empty() {
                outro.cargos.clone()
            } else {
                self.cargos
            },
            meus: if self.meus.is_empty() {
                outro.meus.clone()
            } else {
                self.meus
            },
        }
    }

    fn cargo(&self, id: &str) -> u64 {
        self.cargos.get(id).copied().unwrap_or(0)
    }

    fn publico(&self, gid: &str, canal: &canal) -> bool {
        let tem = self.cargo(gid);
        let todos = canal.regras.iter().find(|regra| regra.id == gid);
        tem & admin != 0 || todos.map_or(tem, |e| e.aplica(tem)) & ver != 0
    }

    fn vejo(&self, gid: &str, uid: Option<&str>, canal: &canal) -> bool {
        let mut tem = self
            .meus
            .iter()
            .fold(self.cargo(gid), |tem, id| tem | self.cargo(id));
        if tem & admin != 0 {
            return true;
        }
        let regras = || canal.regras.iter();
        if let Some(todos) = regras().find(|regra| regra.id == gid) {
            tem = todos.aplica(tem);
        }
        let minha = |regra: &&regra| regra.tipo == porcargo && self.meus.contains(&regra.id);
        let (libera, nega) = regras()
            .filter(minha)
            .fold((0, 0), |(libera, nega), regra| {
                (libera | regra.libera, nega | regra.nega)
            });
        tem = tem & !nega | libera;
        let eu = |regra: &&regra| regra.tipo == porconta && Some(regra.id.as_str()) == uid;
        if let Some(r) = regras().find(eu) {
            tem = r.aplica(tem);
        }
        tem & ver != 0
    }
}

pub fn escolhe(gid: &str, uid: Option<&str>, acesso: &acesso) -> Vec<String> {
    let lista = ordena(gid, uid, acesso);
    let publicos: Vec<String> = lista
        .iter()
        .filter(|canal| !acesso.cargos.is_empty() && canal.escrito() && acesso.publico(gid, canal))
        .take(maxcanais)
        .map(|canal| canal.id.clone())
        .collect();
    if publicos.is_empty() {
        lista
            .first()
            .map(|melhor| melhor.id.clone())
            .into_iter()
            .collect()
    } else {
        publicos
    }
}

pub fn ordena<'a>(gid: &str, uid: Option<&str>, acesso: &'a acesso) -> Vec<&'a canal> {
    let legivel = |canal: &&canal| {
        canal.listavel() && (acesso.cargos.is_empty() || acesso.vejo(gid, uid, canal))
    };
    let mut lista: Vec<&canal> = acesso.canais.iter().filter(legivel).collect();
    lista.sort_by_cached_key(|canal| {
        let oculto = !acesso.cargos.is_empty() && !acesso.publico(gid, canal);
        (oculto, !canal.escrito(), canal.ordem)
    });
    lista
}

#[cfg(test)]
mod testes {
    use super::*;

    const guild: &str = "100";
    const user: Option<&str> = Some("u1");

    fn regra(id: &str, libera: u64, nega: u64) -> regra {
        regra {
            id: id.to_string(),
            tipo: porcargo,
            libera,
            nega,
        }
    }

    fn canal(id: &str, tipo: u64, ordem: i64, regras: Vec<regra>) -> canal {
        canal {
            id: id.to_string(),
            tipo,
            ordem,
            regras,
        }
    }

    fn restrito(id: &str, ordem: i64) -> canal {
        let regras = vec![regra(guild, 0, ver), regra("verified", ver, 0)];
        canal(id, texto, ordem, regras)
    }

    fn acesso(canais: Vec<canal>, meu: &str) -> acesso {
        let cargos = [(guild, ver), ("verified", 0), ("admin", admin)];
        acesso {
            canais,
            cargos: cargos.map(|(id, tem)| (id.to_string(), tem)).into(),
            meus: vec![meu.to_string()],
        }
    }

    #[test]
    fn so_publicos() {
        let escolhidos = |canais| escolhe(guild, user, &acesso(canais, "verified"));
        let publicos = [
            canal("pub1", texto, 0, vec![]),
            canal("pub2", anuncio, 1, vec![]),
        ];
        assert_eq!(
            escolhidos([publicos.to_vec(), vec![restrito("ver1", 0)]].concat()),
            ["pub1", "pub2"]
        );
        assert_eq!(
            escolhidos(vec![restrito("ver1", 0), restrito("ver2", 1)]),
            ["ver1"]
        );
    }

    #[test]
    fn publicos_antes() {
        let canais = vec![
            restrito("verified", 0),
            canal("voice", voz, 1, vec![]),
            canal("public", texto, 2, vec![]),
            canal("staff", texto, 0, vec![regra(guild, 0, ver)]),
        ];
        let lista = |meu| {
            let acesso = acesso(canais.clone(), meu);
            let ids: Vec<String> = ordena(guild, user, &acesso)
                .iter()
                .map(|c| c.id.clone())
                .collect();
            ids
        };
        assert_eq!(lista("verified"), ["public", "voice", "verified"]);
        assert_eq!(lista("admin"), ["public", "voice", "verified", "staff"]);
    }
}
