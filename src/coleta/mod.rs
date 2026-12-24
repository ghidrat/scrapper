mod busca;
mod guild;
mod lateral;
mod passos;
mod pedidos;
mod plano;
#[cfg(test)]
mod testes;

pub use plano::coleta;

use busca::maxbusca;
use serde_json::Value;
use std::fmt;
use std::sync::mpsc::Receiver;

pub const cota: usize = 95;
const maxguilds: usize = 10;
const grande: usize = 1_000;

pub type eventos = Receiver<(usize, evento)>;

#[derive(Debug)]
pub enum evento {
    status(&'static str),
    dono(String),
    membros(Vec<Value>),
    cega,
    fim { via: &'static str, total: usize },
    falha(erro),
}

#[derive(Clone, Debug, PartialEq)]
pub enum erro {
    negado(String),
    outro(String),
}

pub struct alvo {
    pub gid: String,
    pub completa: bool,
    pub cega: bool,
    pub canais: Vec<String>,
    pub membros: usize,
    pub palpite: usize,
    pub sabidos: Vec<Value>,
    pub dono: Option<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct sabe {
    grupo: bool,
    avulsa: bool,
    largas: Option<bool>,
    porbusca: usize,
    juntas: bool,
    porguild: bool,
    calada: bool,
}

impl evento {
    pub fn ultimo(&self) -> bool {
        matches!(self, Self::cega | Self::fim { .. } | Self::falha(_))
    }
}

impl fmt::Display for erro {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::negado(motivo) => write!(f, "Gateway recusou autenticação (4004): {motivo}"),
            Self::outro(msg) => f.write_str(msg),
        }
    }
}

impl From<&str> for erro {
    fn from(msg: &str) -> Self {
        Self::outro(msg.to_string())
    }
}

impl From<String> for erro {
    fn from(msg: String) -> Self {
        Self::outro(msg)
    }
}

impl Default for sabe {
    fn default() -> Self {
        Self {
            grupo: false,
            avulsa: false,
            largas: None,
            porbusca: maxbusca,
            juntas: false,
            porguild: false,
            calada: false,
        }
    }
}

impl sabe {
    fn recua(&mut self) -> bool {
        let antes = (self.largas, self.porbusca);
        self.largas = self.largas.or(Some(false));
        if !self.juntas {
            self.porbusca = 1;
        }
        antes != (self.largas, self.porbusca)
    }
}
