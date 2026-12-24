use super::ctx;
use crate::app::tela;
use crate::discord::junta;
use crate::discord::membro::membro;
use crate::gate::{achador, alvo};
use crate::perfis::leitor;
use crate::sync::trava;
use serde_json::{json, Value};
use std::ops::RangeInclusive;
use std::thread;

const tamid: RangeInclusive<usize> = 17..=20;
const minimo: usize = 2;

pub fn perfil(tela: tela, ctx: ctx, gid: String, uid: String) {
    let Some(leitor) = trava(&ctx.sessao).leitor.clone() else {
        return;
    };
    thread::spawn(move || {
        tela.manda(&match leitor.le_ja(&uid, &gid) {
            Ok(perfil) => json!({ "type": "perfil", "gid": gid, "campos": *perfil.campos }),
            Err(falha) => json!({
                "type": "semperfil", "gid": gid, "uid": uid, "msg": falha.to_string()
            }),
        });
    });
}

pub fn busca(tela: tela, ctx: ctx, gid: String, q: String) {
    let q = q.trim().to_string();
    if q.is_empty() || gid.is_empty() {
        return;
    }
    let sessao = trava(&ctx.sessao);
    let Some(leitor) = sessao.leitor.clone() else {
        return;
    };
    let procura = procura {
        leitor,
        achador: sessao.achador.clone(),
        dono: sessao.donos.get(&gid).cloned(),
        gid: Some(gid.clone()).filter(|id| numero(id)),
        porid: tamid.contains(&q.len()) && numero(&q),
        q,
    };
    thread::spawn(move || {
        let membros = procura.roda();
        tela.manda(&json!({ "type": "achados", "gid": gid, "membros": membros }));
    });
}

pub fn limpa(tela: tela, ctx: ctx) {
    thread::spawn(move || {
        ctx.cache.limpa();
        tela.manda(&json!({ "type": "limpou" }));
    });
}

struct procura {
    leitor: leitor,
    achador: Option<achador>,
    dono: Option<String>,
    gid: Option<String>,
    q: String,
    porid: bool,
}

impl procura {
    fn roda(&self) -> Vec<Value> {
        let mut membros = self.na_guild();
        if self.porid {
            self.poe_perfil(&mut membros);
        }
        membros
    }

    fn na_guild(&self) -> Vec<Value> {
        let mut membros: Vec<Value> = Vec::new();
        let (Some(gid), Some(achador)) = (&self.gid, &self.achador) else {
            return membros;
        };
        if !self.porid && self.q.chars().count() < minimo {
            return membros;
        }
        let q = self.q.clone();
        let alvo = if self.porid {
            alvo::id(q)
        } else {
            alvo::nome(q)
        };
        for cru in achador.acha(gid, alvo) {
            let Some(mut membro) = self.monta(&cru, gid) else {
                continue;
            };
            if let Some(campos) = self.leitor.cache.acha(gid, &membro) {
                junta(&mut membro, &campos);
            }
            if membros.iter().all(|outro| outro["id"] != membro["id"]) {
                membros.push(membro);
            }
        }
        membros
    }

    fn poe_perfil(&self, membros: &mut Vec<Value>) {
        let gid = self.gid.as_deref().unwrap_or("");
        let Ok(perfil) = self.leitor.le_ja(&self.q, gid) else {
            return;
        };
        let local = &perfil.cru["guild_member"];
        if membros.is_empty() && local.is_object() {
            let mut cru = json!({ "user": perfil.cru["user"] });
            junta(&mut cru, local);
            membros.extend(self.monta(&cru, gid));
        }
        if let Some(membro) = membros.iter_mut().find(|membro| membro["id"] == self.q) {
            junta(membro, &perfil.campos);
        }
    }

    fn monta(&self, cru: &Value, gid: &str) -> Option<Value> {
        membro(cru, gid, self.dono.as_deref())
    }
}

fn numero(id: &str) -> bool {
    id.bytes().all(|b| b.is_ascii_digit())
}
