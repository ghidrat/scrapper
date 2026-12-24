mod busca;
pub mod canais;
mod conn;
mod laco;
mod sessao;
mod zlib;

pub use busca::{achador, alvo};

use crate::coleta::{erro, evento, eventos};
use crate::discord::props::props;
use canais::acesso;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub const fechado: &str = "Conexão com o Gateway encerrada.";

pub type sinal = Arc<dyn Fn() -> bool + Send + Sync>;

#[derive(Clone, Debug)]
pub struct login {
    pub user: Value,
    pub guilds: Vec<Value>,
    pub token: Option<String>,
}

pub struct tarefa {
    pub gid: String,
    pub completa: bool,
    pub acesso: Option<acesso>,
}

struct pedido {
    tarefas: Vec<tarefa>,
    parou: sinal,
    eventos: Sender<(usize, evento)>,
}

enum ordem {
    login { volta: Sender<Result<login, gerro>> },
    coleta(pedido),
    busca(busca::busca),
    fim,
}

pub struct gate {
    ordens: Sender<ordem>,
    fim: Arc<AtomicBool>,
}

impl gate {
    pub fn abre(token: String, props: props) -> Self {
        let (ordens, caixa) = mpsc::channel();
        let fim = Arc::new(AtomicBool::new(false));
        let mut laco = laco::laco::new(token, props, caixa, fim.clone());
        thread::spawn(move || laco.roda());
        Self { ordens, fim }
    }

    pub fn login(&self, prazo: Duration) -> Result<login, gerro> {
        let (volta, resp) = mpsc::channel();
        self.ordens
            .send(ordem::login { volta })
            .map_err(|_| gerro::new(fechado))?;
        resp.recv_timeout(prazo)
            .map_err(|_| gerro::new("Tempo esgotado aguardando login no Gateway."))?
    }

    pub fn coleta(&self, tarefas: Vec<tarefa>, parou: sinal) -> Result<eventos, gerro> {
        let (eventos, recebe) = mpsc::channel();
        let pedido = pedido {
            tarefas,
            parou,
            eventos,
        };
        self.ordens
            .send(ordem::coleta(pedido))
            .map_err(|_| gerro::new(fechado))?;
        Ok(recebe)
    }

    pub fn achador(&self) -> achador {
        achador::new(self.ordens.clone())
    }
}

impl Drop for gate {
    fn drop(&mut self) {
        self.fim.store(true, Ordering::SeqCst);
        let _ = self.ordens.send(ordem::fim);
    }
}

pub const recusado: u16 = 4004;

#[derive(Clone, Debug)]
pub struct gerro {
    pub codigo: Option<u16>,
    pub msg: String,
}

impl gerro {
    pub fn new(msg: impl Into<String>) -> Self {
        Self {
            codigo: None,
            msg: msg.into(),
        }
    }

    pub fn nega(motivo: &str) -> Self {
        let msg = if motivo.is_empty() {
            "Authentication failed"
        } else {
            motivo
        };
        Self {
            codigo: Some(recusado),
            msg: msg.to_string(),
        }
    }

    pub fn negado(&self) -> bool {
        self.codigo == Some(recusado)
    }
}

impl From<gerro> for erro {
    fn from(erro: gerro) -> Self {
        if erro.negado() {
            Self::negado(erro.msg)
        } else {
            Self::outro(erro.msg)
        }
    }
}
