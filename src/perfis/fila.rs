use super::leitura::{falha, leitor};
use crate::sync::trava;
use crate::tempo::segs;
use serde_json::Value;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread;

pub(super) const leitores: usize = 2;
const niveis: usize = 4;

type resposta = (String, Result<Arc<Value>, falha>);

pub struct raia {
    fila: Arc<fila>,
    pub respostas: Receiver<resposta>,
}

#[derive(Default)]
struct fila {
    espera: Mutex<espera>,
    mudou: Condvar,
    parada: AtomicBool,
}

#[derive(Default)]
struct espera {
    filas: [VecDeque<item>; niveis],
    fechada: bool,
}

struct item {
    uid: String,
    gid: String,
    hora: u64,
}

impl raia {
    pub fn abre(leitor: &leitor) -> Self {
        leitor.comeca();
        let fila = Arc::new(fila::default());
        let (envia, respostas) = mpsc::channel();
        for _ in 0..leitores {
            let (leitor, fila, envia) = (leitor.clone(), fila.clone(), envia.clone());
            thread::spawn(move || fila.atende(&leitor, &envia));
        }
        Self { fila, respostas }
    }

    pub fn pede(&self, nivel: usize, uid: &str, gid: &str) {
        let item = item {
            uid: uid.to_string(),
            gid: gid.to_string(),
            hora: segs(),
        };
        trava(&self.fila.espera).filas[nivel.min(niveis - 1)].push_back(item);
        self.fila.mudou.notify_one();
    }

    pub fn fecha(&self) {
        trava(&self.fila.espera).fechada = true;
        self.fila.mudou.notify_all();
    }
}

impl Drop for raia {
    fn drop(&mut self) {
        self.fila.para();
    }
}

impl fila {
    fn para(&self) {
        let _espera = trava(&self.espera);
        self.parada.store(true, Ordering::SeqCst);
        self.mudou.notify_all();
    }

    fn parada(&self) -> bool {
        self.parada.load(Ordering::SeqCst)
    }

    fn proximo(&self) -> Option<item> {
        let mut espera = trava(&self.espera);
        while !self.parada() {
            let prox = espera.filas.iter_mut().find_map(VecDeque::pop_front);
            if prox.is_some() || espera.fechada {
                return prox;
            }
            espera = self
                .mudou
                .wait(espera)
                .unwrap_or_else(PoisonError::into_inner);
        }
        None
    }

    fn atende(&self, leitor: &leitor, respostas: &Sender<resposta>) {
        while let Some(item { uid, gid, hora }) = self.proximo() {
            let resp = match leitor.cache.desde(hora, &gid, &uid) {
                Some(campos) => Ok(campos),
                None => leitor
                    .le(&uid, &gid, &|| self.parada())
                    .map(|perfil| perfil.campos),
            };
            match resp {
                Err(falha::parou) => return,
                Err(falha::conta(_)) => self.para(),
                _ => {}
            }
            if respostas.send((uid, resp)).is_err() {
                return;
            }
        }
    }
}
