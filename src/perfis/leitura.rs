use super::lidos::{cache, geral};
use super::limites;
use super::ritmo::{maxpausa, minuto, modo, quem, recusado, ritmo, vez};
use crate::discord::perfil::campos;
use crate::discord::rest::{api, dorme, invalido, resp};
use crate::sync::trava;
use crate::tempo::agora;
use serde_json::Value;
use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

const paciencia: Duration = Duration::from_secs(20);
const revisa: Duration = Duration::from_millis(100);
const tentativas: u32 = 2;
const intervalo: Duration = Duration::from_millis(300);
const semrede: Duration = Duration::from_secs(10);
const aviso: i64 = minuto + minuto / 10;

type freio = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
pub struct leitor {
    pub cache: Arc<cache>,
    api: api,
    modo: Arc<Mutex<modo>>,
    ritmo: Arc<(Mutex<ritmo>, Condvar)>,
    freia: freio,
    caiu: Arc<AtomicBool>,
    conta: String,
}

pub struct perfil {
    pub cru: Value,
    pub campos: Arc<Value>,
}

pub struct previsao {
    pub resta: i64,
    pub volta: Option<i64>,
}

#[derive(Debug)]
pub enum falha {
    parou,
    perfil(String),
    conta(String),
}

impl fmt::Display for falha {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            falha::parou => write!(f, "O Discord demorou para responder. Tente de novo."),
            falha::perfil(msg) | falha::conta(msg) => write!(f, "{msg}"),
        }
    }
}

impl leitor {
    pub fn new(api: api, cache: Arc<cache>, modo: Arc<Mutex<modo>>, freia: freio) -> Self {
        Self {
            cache,
            api,
            modo,
            ritmo: Arc::default(),
            freia,
            caiu: Arc::default(),
            conta: String::new(),
        }
    }

    pub fn retoma(&mut self, conta: &str) {
        self.conta = conta.to_string();
        if let Some(ritmo) = limites::carrega(conta) {
            *trava(&self.ritmo.0) = ritmo;
        }
    }

    pub fn salva(&self) {
        self.cache.salva();
        self.salva_ritmo();
    }

    pub fn salva_ritmo(&self) {
        if !self.conta.is_empty() {
            limites::salva(&self.conta, &trava(&self.ritmo.0));
        }
    }

    pub fn comeca(&self) {
        trava(&self.ritmo.0).comeca();
        self.caiu.store(false, Ordering::SeqCst);
    }

    pub fn le(&self, uid: &str, gid: &str, parou: &dyn Fn() -> bool) -> Result<perfil, falha> {
        self.pede(uid, gid, quem::scan, parou)
    }

    pub fn le_ja(&self, uid: &str, gid: &str) -> Result<perfil, falha> {
        let pediu = Instant::now();
        self.pede(uid, gid, quem::pessoa, &|| pediu.elapsed() > paciencia)
    }

    pub fn caiu(&self) -> bool {
        self.caiu.load(Ordering::SeqCst)
    }

    pub fn previsao(&self, quantos: usize) -> previsao {
        let (agora, modo) = (agora(), *trava(&self.modo));
        let agenda = trava(&self.ritmo.0).previsao(agora, modo, quantos);
        previsao {
            resta: agenda.leva / 1_000,
            volta: Some(agenda.proximo).filter(|proximo| proximo - agora > aviso),
        }
    }

    fn pede(
        &self,
        uid: &str,
        gid: &str,
        quem: quem,
        parou: &dyn Fn() -> bool,
    ) -> Result<perfil, falha> {
        let guild = if gid.is_empty() {
            String::new()
        } else {
            format!("guild_id={gid}&")
        };
        let rota = format!(
            "/users/{uid}/profile?{guild}with_mutual_guilds=false&with_mutual_friends_count=false"
        );
        let (mut falhas, mut recusas) = (0, 0);
        loop {
            self.vez(quem, parou)?;
            let resp = self.api.envia("GET", &rota, None);
            self.aprende(&resp);
            let offline = resp.is_err();
            let msg = match resp {
                Ok(resp {
                    status: 200,
                    json: Some(cru),
                    ..
                }) => return Ok(self.guarda(cru, uid, gid)),
                Ok(resp { status: 200, .. }) => {
                    return Err(falha::perfil("Resposta inválida do perfil.".to_string()))
                }
                Ok(resp { status: 401, .. }) => return Err(falha::conta(invalido.to_string())),
                Ok(resp {
                    status: 429,
                    pausa: Some(_),
                    ..
                }) => {
                    recusas += 1;
                    if quem == quem::pessoa && recusas == maxpausa {
                        return Err(falha::perfil(recusado.to_string()));
                    }
                    continue;
                }
                Ok(resp { status: 429, .. }) => {
                    return Err(falha::conta(
                        "O Discord bloqueou os pedidos por enquanto (429).".to_string(),
                    ))
                }
                Ok(resp) if resp.status < 500 => return Err(falha::perfil(resp.msg())),
                Ok(resp) => resp.msg(),
                Err(msg) => msg,
            };
            falhas += 1;
            if falhas <= tentativas {
                dorme(intervalo * falhas, parou);
            } else if offline && quem == quem::scan {
                self.caiu.store(true, Ordering::SeqCst);
                dorme(semrede, parou);
            } else {
                return Err(falha::perfil(msg));
            }
        }
    }

    fn vez(&self, quem: quem, parou: &dyn Fn() -> bool) -> Result<(), falha> {
        let mut ritmo = trava(&self.ritmo.0);
        while !parou() {
            let modo = *trava(&self.modo);
            let falta = match ritmo.entra(agora(), quem, modo) {
                vez::vai => return Ok(()),
                vez::espera(falta) => falta,
                vez::nunca(motivo) => return Err(falha::conta(motivo.to_string())),
            };
            if quem == quem::pessoa && falta > paciencia {
                return Err(falha::perfil(format!(
                    "Limite de perfis do Discord. Tente de novo {}.",
                    em(falta)
                )));
            }
            let falta = falta.min(revisa);
            ritmo = self
                .ritmo
                .1
                .wait_timeout(ritmo, falta)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        Err(falha::parou)
    }

    fn aprende(&self, resp: &Result<resp, String>) {
        let longa = {
            let mut ritmo = trava(&self.ritmo.0);
            match resp {
                Ok(resp) => {
                    self.caiu.store(false, Ordering::SeqCst);
                    ritmo.sai(agora(), resp)
                }
                Err(_) => {
                    ritmo.esquece();
                    false
                }
            }
        };
        if longa {
            *trava(&self.modo) = modo::lento;
            (self.freia)();
            self.salva_ritmo();
        }
        self.ritmo.1.notify_all();
    }

    fn guarda(&self, cru: Value, uid: &str, gid: &str) -> perfil {
        let campos = Arc::new(campos(&cru, gid));
        self.cache.guarda(gid, uid, geral(&cru), campos.clone());
        perfil { cru, campos }
    }
}

fn em(falta: Duration) -> String {
    match falta.as_secs() {
        segs @ 0..=90 => format!("em {segs} segundos"),
        segs => format!("em {} minutos", segs.div_ceil(60)),
    }
}
