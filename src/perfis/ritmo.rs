use crate::discord::rest::resp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::time::Duration;

const seg: i64 = 1_000;
pub const minuto: i64 = 60 * seg;
const hora: i64 = 60 * minuto;

const maximo: usize = 60;
const pessoal: usize = 58;

const longa: i64 = 5 * minuto;
const folga: i64 = seg;
pub const maxpausa: u32 = 3;
const maxnega: u32 = 200;

pub const recusado: &str = "Muitos pedidos recusados pela API (429).";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum modo {
    lento,
    #[default]
    padrao,
    rapido,
}

#[derive(Clone, Copy, PartialEq)]
pub enum quem {
    scan,
    pessoa,
}

#[derive(Debug, PartialEq)]
pub enum vez {
    vai,
    espera(Duration),
    nunca(&'static str),
}

pub struct agenda {
    pub proximo: i64,
    pub leva: i64,
}

struct taxa {
    porminuto: usize,
    porhora: usize,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct ritmo {
    #[serde(rename = "sent")]
    envios: VecDeque<i64>,
    #[serde(rename = "paused_until")]
    ate: i64,
    #[serde(rename = "learned_quota")]
    cota: Option<cota>,
    #[serde(rename = "last_used")]
    uso: i64,
    #[serde(skip)]
    pausas: u32,
    #[serde(skip)]
    negados: u32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
struct cota {
    #[serde(rename = "per_minute")]
    porminuto: usize,
    #[serde(rename = "until")]
    ate: i64,
}

impl modo {
    pub fn le(prefs: &Value) -> Self {
        match (prefs["speed"].as_str(), prefs["workers"].as_u64()) {
            (Some("slow"), _) | (None, Some(2)) => modo::lento,
            (Some("fast"), _) | (None, Some(6)) => modo::rapido,
            _ => modo::padrao,
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            modo::lento => "slow",
            modo::padrao => "normal",
            modo::rapido => "fast",
        }
    }

    fn taxa(self) -> taxa {
        let (porminuto, porhora) = match self {
            modo::lento => (15, 240),
            modo::padrao => (25, 1_500),
            modo::rapido => (50, 3_000),
        };
        taxa { porminuto, porhora }
    }
}

impl ritmo {
    pub fn comeca(&mut self) {
        self.pausas = 0;
        self.negados = 0;
    }

    pub fn entra(&mut self, agora: i64, quem: quem, modo: modo) -> vez {
        self.acerta(agora);
        while self.envios.front().is_some_and(|&t| agora - t >= hora) {
            self.envios.pop_front();
        }
        self.expira(agora);
        if quem == quem::scan {
            if self.pausas >= maxpausa {
                return vez::nunca(recusado);
            }
            if self.negados >= maxnega {
                return vez::nunca("O Discord recusou a leitura de perfis para esta conta (403).");
            }
        }
        match u64::try_from(self.proxima(quem, modo) - agora) {
            Ok(espera) if espera > 0 => vez::espera(Duration::from_millis(espera)),
            _ => {
                self.envios.push_back(agora);
                vez::vai
            }
        }
    }

    pub fn sai(&mut self, agora: i64, resp: &resp) -> bool {
        self.acerta(agora);
        let pausa = resp.pausa.map(|pausa| pausa.as_millis() as i64);
        let recusa = resp.status == 429;
        let avisa = recusa && pausa.is_some_and(|pausa| pausa > longa) && self.ate - agora <= longa;
        if recusa {
            self.envios.pop_back();
            if pausa.is_some() && agora >= self.ate {
                self.pausas += 1;
                if !avisa && self.pausas == 1 {
                    self.aprende(agora);
                }
            }
        } else {
            self.pausas = 0;
            self.negados = if resp.status == 403 {
                self.negados + 1
            } else {
                0
            };
        }
        if let Some(pausa) = pausa {
            self.ate = self.ate.max(agora + pausa + folga);
        }
        avisa
    }

    pub fn esquece(&mut self) {
        self.envios.pop_back();
    }

    pub fn previsao(&self, agora: i64, modo: modo, quantos: usize) -> agenda {
        let mut copia = self.clone();
        let mut t = agora;
        let mut proximo = None;
        for _ in 0..quantos {
            copia.expira(t);
            t = t.max(copia.proxima(quem::scan, modo));
            copia.envios.push_back(t);
            proximo.get_or_insert(t);
        }
        agenda {
            proximo: proximo.unwrap_or(agora),
            leva: t - agora,
        }
    }

    fn acerta(&mut self, agora: i64) {
        let atraso = self.uso - agora;
        if atraso > 0 {
            self.envios.iter_mut().for_each(|t| *t -= atraso);
            self.ate -= atraso;
            if let Some(cota) = &mut self.cota {
                cota.ate -= atraso;
            }
        }
        self.uso = agora;
    }

    fn aprende(&mut self, agora: i64) {
        let aceitos = self
            .envios
            .iter()
            .rev()
            .take_while(|&&t| agora - t < minuto)
            .count();
        let limite = self.limite();
        self.cota = Some(cota {
            porminuto: aceitos.clamp(limite / 2, limite),
            ate: agora + hora,
        });
    }

    fn expira(&mut self, agora: i64) {
        self.cota.take_if(|cota| cota.ate < agora);
    }

    fn limite(&self) -> usize {
        self.cota.map_or(maximo, |cota| cota.porminuto.max(1))
    }

    fn proxima(&self, quem: quem, modo: modo) -> i64 {
        let taxa { porminuto, porhora } = match quem {
            quem::scan => modo.taxa(),
            quem::pessoa => taxa {
                porminuto: pessoal,
                porhora: usize::MAX,
            },
        };
        let porminuto = (self.limite() * porminuto / maximo).max(1);
        let quando = self
            .ate
            .max(self.vaga(minuto, porminuto))
            .max(self.vaga(hora, porhora));
        match quem {
            quem::scan => quando.max(self.vaga(minuto / porminuto as i64, 1)),
            quem::pessoa => quando,
        }
    }

    fn vaga(&self, prazo: i64, quantos: usize) -> i64 {
        self.envios
            .len()
            .checked_sub(quantos)
            .map_or(0, |i| self.envios[i] + prazo)
    }
}

#[cfg(test)]
#[path = "testes.rs"]
mod testes;
