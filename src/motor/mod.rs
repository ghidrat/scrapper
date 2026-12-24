mod bot;
mod demo;
mod login;
mod membros;
mod procura;
mod quadro;
mod reserva;
mod scan;

pub use procura::{busca, limpa, perfil};

use crate::app::tela;
use crate::disco::prefs;
use crate::discord::junta;
use crate::discord::props::props;
use crate::discord::rest::api;
use crate::gate::{achador, gate};
use crate::perfis::{cache, leitor, modo};
use crate::sync::{trava, vez};
use quadro::lista;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use std::thread;

const todas: &str = "__all__";
const encerrada: &str = "Sessão encerrada.";

pub enum ordem {
    entra {
        token: String,
    },
    sai,
    guild {
        gid: String,
        vez: u64,
    },
    todos {
        vez: u64,
    },
    scan {
        gid: String,
        uids: Option<Vec<String>>,
        denovo: bool,
        lista: u64,
        scan: u64,
    },
    perfil {
        gid: String,
        uid: String,
    },
}

#[derive(Clone)]
pub struct ctx {
    pub lista: vez,
    pub scan: vez,
    pub modo: Arc<Mutex<modo>>,
    pub sessao: Arc<Mutex<sessao>>,
    pub cache: Arc<cache>,
}

#[derive(Default)]
pub struct sessao {
    pub demo: bool,
    pub leitor: Option<leitor>,
    achador: Option<achador>,
    donos: HashMap<String, String>,
}

struct cred {
    auth: String,
    bot: bool,
}

struct motor {
    tela: tela,
    ctx: ctx,
    api: api,
    props: props,
    leitor: leitor,
    cred: Option<cred>,
    gate: Option<gate>,
    demo: bool,
    conta: Option<Value>,
    guilds: Vec<Value>,
    lista: lista,
}

impl Default for ctx {
    fn default() -> Self {
        Self {
            lista: vez::default(),
            scan: vez::default(),
            modo: Arc::new(Mutex::new(modo::le(&prefs()))),
            sessao: Arc::default(),
            cache: cache::abre(),
        }
    }
}

pub fn liga(caixa: Receiver<ordem>, tela: tela, ctx: ctx) {
    thread::spawn(move || {
        let mut motor = motor::new(tela, ctx);
        for ordem in caixa {
            motor.trata(ordem);
        }
    });
}

fn monta(api: &api, ctx: &ctx, tela: &tela) -> leitor {
    let tela = tela.clone();
    let freia = move || tela.manda(&json!({ "type": "freio" }));
    leitor::new(
        api.clone(),
        ctx.cache.clone(),
        ctx.modo.clone(),
        Arc::new(freia),
    )
}

impl motor {
    fn new(tela: tela, ctx: ctx) -> Self {
        let api = api::new();
        Self {
            leitor: monta(&api, &ctx, &tela),
            tela,
            ctx,
            api,
            props: props::padrao(),
            cred: None,
            gate: None,
            demo: false,
            conta: None,
            guilds: Vec::new(),
            lista: lista::default(),
        }
    }

    fn trata(&mut self, ordem: ordem) {
        match ordem {
            ordem::entra { token } => self.entra(&token),
            ordem::sai => self.sai(),
            ordem::guild { gid, vez } => self.le_guild(&gid, vez),
            ordem::todos { vez } => self.le_todas(vez),
            ordem::scan {
                gid,
                uids,
                denovo,
                lista,
                scan,
            } => {
                if self.lista.id == gid {
                    let parou = self.sinal_scan(self.sinal_lista(lista), scan);
                    self.comeca_scan(uids, denovo, &parou);
                }
            }
            ordem::perfil { gid, uid } => {
                if let Some(membro) = self.lista.membro(&uid).filter(|_| self.demo) {
                    let campos = demo::perfil(membro);
                    junta(membro, &campos);
                    self.manda(json!({ "type": "perfil", "gid": gid, "campos": campos }));
                }
            }
        }
    }

    fn autentica(&mut self, auth: String, bot: bool) {
        self.api = self.api.com(auth.clone(), self.props.clone());
        self.leitor = monta(&self.api, &self.ctx, &self.tela);
        self.cred = Some(cred { auth, bot });
    }

    fn publica(&self) {
        let mut sessao = trava(&self.ctx.sessao);
        sessao.demo = self.demo;
        sessao.leitor = self.cred.as_ref().map(|_| self.leitor.clone());
        sessao.achador = self.gate.as_ref().map(gate::achador);
    }

    fn pessoal(&self) -> bool {
        self.cred.as_ref().is_some_and(|cred| !cred.bot)
    }

    fn manda(&self, ev: Value) {
        self.tela.manda(&ev);
    }

    fn diz(&self, msg: &str) {
        self.manda(json!({ "type": "status", "gid": self.lista.id, "msg": msg }));
    }

    fn status(&mut self, msg: &str) {
        if self.lista.status != msg {
            self.lista.status = msg.to_string();
            self.diz(msg);
        }
    }
}
