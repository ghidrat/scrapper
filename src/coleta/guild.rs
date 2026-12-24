use super::alvo;
use super::busca::varre;
use super::lateral::lateral;
use std::collections::HashSet;
use std::time::{Duration, Instant};

const primeira: Duration = Duration::from_millis(2_500);
const seguinte: Duration = Duration::from_millis(3_500);

pub struct guild {
    pub alvo: alvo,
    pub vistos: HashSet<String>,
    pub pronta: bool,
    pub fase: fase,
    pub completa: Option<completa>,
    pub volta: Option<Instant>,
    pub voltas: u8,
    pub varre: Option<varre>,
    pub sozinha: bool,
    pub quedas: u8,
    pub antes: usize,
}

pub enum fase {
    espera,
    completa,
    lateral(Box<lateral>),
    volta(Instant),
    fechada,
}

pub struct completa {
    pub nonce: String,
    enviada: Instant,
    pub ouvida: Option<Instant>,
    pub partes: HashSet<u64>,
}

impl guild {
    pub fn new(alvo: alvo) -> Self {
        Self {
            alvo,
            vistos: HashSet::new(),
            pronta: false,
            fase: fase::espera,
            completa: None,
            volta: None,
            voltas: 0,
            varre: None,
            sozinha: false,
            quedas: 0,
            antes: 0,
        }
    }

    pub fn espera(&self) -> bool {
        !self.pronta && matches!(self.fase, fase::espera)
    }

    pub fn lendo(&self) -> bool {
        matches!(self.fase, fase::completa | fase::lateral(_))
    }

    pub fn pedindo(&self) -> bool {
        match &self.fase {
            fase::completa => self.completa.is_some(),
            fase::lateral(lista) => lista.enviada.is_some(),
            _ => false,
        }
    }
}

impl completa {
    pub fn new(nonce: String, enviada: Instant) -> Self {
        Self {
            nonce,
            enviada,
            ouvida: None,
            partes: HashSet::new(),
        }
    }

    pub fn acabou(&self, agora: Instant) -> bool {
        match self.ouvida {
            Some(ouvida) => agora.duration_since(ouvida) >= seguinte,
            None => agora.duration_since(self.enviada) >= primeira,
        }
    }
}
