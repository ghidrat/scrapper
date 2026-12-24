use crate::app::{ev, tela};
use crate::disco;
use crate::motor::{self, ctx, ordem};
use crate::perfis::modo;
use crate::sync::trava;
use crate::win;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::sync::mpsc::Sender;
use tao::event_loop::EventLoopProxy;
use tao::window::Window;

#[derive(Deserialize)]
#[serde(tag = "type")]
enum pedido {
    entra {
        token: String,
    },
    sai,
    guild {
        gid: String,
    },
    todos,
    scan {
        gid: String,
        uids: Option<Vec<String>>,
        #[serde(default)]
        denovo: bool,
    },
    para,
    perfil {
        gid: String,
        uid: String,
    },
    busca {
        gid: String,
        texto: String,
    },
    prefs,
    salva {
        prefs: Value,
    },
    limpa,
    exporta {
        nome: String,
        texto: String,
    },
    abre {
        alvo: String,
    },
    copia {
        texto: String,
    },
    cola,
    janela {
        acao: acao,
    },
}

#[derive(Deserialize)]
enum acao {
    mini,
    maxi,
    arrasta,
    fecha,
}

pub struct ipc {
    proxy: EventLoopProxy<ev>,
    tela: tela,
    ctx: ctx,
    ordens: Sender<ordem>,
}

impl ipc {
    pub fn new(proxy: EventLoopProxy<ev>, tela: tela, ctx: ctx, ordens: Sender<ordem>) -> Self {
        Self {
            proxy,
            tela,
            ctx,
            ordens,
        }
    }

    pub fn trata(&self, msg: &str, janela: &Window) {
        let Ok(pedido) = serde_json::from_str(msg) else {
            return;
        };
        match pedido {
            pedido::entra { token } => {
                self.larga();
                self.manda(ordem::entra { token });
            }
            pedido::sai => {
                self.larga();
                self.manda(ordem::sai);
            }
            pedido::guild { gid } => {
                let vez = self.larga();
                self.manda(ordem::guild { gid, vez });
            }
            pedido::todos => {
                let vez = self.larga();
                self.manda(ordem::todos { vez });
            }
            pedido::scan { gid, uids, denovo } => {
                let (lista, scan) = (self.ctx.lista.atual(), self.ctx.scan.avanca());
                self.manda(ordem::scan {
                    gid,
                    uids,
                    denovo,
                    lista,
                    scan,
                });
            }
            pedido::para => {
                self.ctx.scan.avanca();
            }
            pedido::perfil { gid, uid } => {
                if trava(&self.ctx.sessao).demo {
                    self.manda(ordem::perfil { gid, uid });
                } else {
                    motor::perfil(self.tela.clone(), self.ctx.clone(), gid, uid);
                }
            }
            pedido::busca { gid, texto } => {
                motor::busca(self.tela.clone(), self.ctx.clone(), gid, texto)
            }
            pedido::prefs => self
                .tela
                .manda(&json!({ "type": "prefs", "prefs": disco::prefs() })),
            pedido::salva { prefs } => {
                *trava(&self.ctx.modo) = modo::le(&prefs);
                disco::salva(&prefs);
            }
            pedido::limpa => motor::limpa(self.tela.clone(), self.ctx.clone()),
            pedido::exporta { nome, texto } => {
                self.tela.manda(&match disco::exporta(&nome, &texto) {
                    Ok(nome) => json!({ "type": "salvou", "nome": nome }),
                    Err(msg) => json!({ "type": "erro", "msg": msg }),
                })
            }
            pedido::abre { alvo } => abre(&alvo),
            pedido::copia { texto } => {
                win::copia(&texto);
                self.tela.manda(&json!({ "type": "copiou" }));
            }
            pedido::cola => self
                .tela
                .manda(&json!({ "type": "cola", "texto": win::cola() })),
            pedido::janela { acao } => self.mexe(&acao, janela),
        }
    }

    fn larga(&self) -> u64 {
        self.ctx.scan.avanca();
        self.ctx.lista.avanca()
    }

    fn manda(&self, ordem: ordem) {
        let _ = self.ordens.send(ordem);
    }

    fn mexe(&self, acao: &acao, janela: &Window) {
        match acao {
            acao::mini => janela.set_minimized(true),
            acao::maxi => {
                let maxi = !janela.is_maximized();
                janela.set_maximized(maxi);
                self.tela.manda(&json!({ "type": "janela", "maxi": maxi }));
            }
            acao::arrasta => {
                let _ = janela.drag_window();
            }
            acao::fecha => {
                let _ = self.proxy.send_event(ev::fecha);
            }
        }
    }
}

fn abre(alvo: &str) {
    if alvo == "exports" {
        let pasta = disco::exports();
        let _ = fs::create_dir_all(&pasta);
        win::abre(pasta);
    } else if eh_perfil(alvo) {
        win::abre(alvo);
    }
}

fn eh_perfil(alvo: &str) -> bool {
    let uid = alvo.strip_prefix("discord://-/users/").unwrap_or("");
    !uid.is_empty() && uid.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_abre_perfil() {
        assert!(eh_perfil("discord://-/users/300000000000000001"));
        for alvo in [
            "",
            "discord://-/users/",
            "discord://-/users/1&calc",
            "discord://-/users/1\"&calc",
            "discord://x&calc",
            "C:\\app\\exports\\..\\..\\Windows\\System32\\calc.exe",
            "https://example.com",
        ] {
            assert!(!eh_perfil(alvo), "{alvo}");
        }
    }
}
