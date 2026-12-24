use super::membros::leitura;
use super::motor;
use super::scan::scan;
use crate::coleta::erro;
use crate::discord::guild::bits;
use crate::discord::rest::{api, dorme, invalido, resp};
use crate::discord::{textos, txt};
use crate::gate::canais::{acesso, canal, ordena};
use crate::gate::sinal;
use crate::tempo::ms;
use serde_json::{json, Value};
use std::time::Duration;

const pagina: usize = 1_000;
const paginas: usize = 2_000;
const esperas: usize = 12;
const padrao: f64 = 2_000.0;
const longa: f64 = 30.0;

const maxcanais: usize = 5;
const porcanal: usize = 2;
const lote: usize = 100;

impl motor {
    pub(super) fn reserva(
        &mut self,
        leitura: &mut leitura,
        fim: Result<&'static str, erro>,
        scan: &mut Option<scan>,
        parou: &sinal,
    ) -> Result<&'static str, erro> {
        if leitura.busca && self.busca(leitura, scan, parou) {
            return Ok("members-search");
        }
        self.diz("Buscando participantes nos canais acessíveis…");
        self.le_autores(leitura, scan, parou)?;
        match fim {
            Err(erro::negado(motivo)) if self.lista.membros.is_empty() => Err(erro::negado(motivo)),
            _ => Ok("channels"),
        }
    }

    fn busca(&mut self, leitura: &leitura, scan: &mut Option<scan>, parou: &sinal) -> bool {
        let rota = format!("/guilds/{}/members-search", leitura.id);
        let mut corpo = json!({ "limit": pagina });
        let mut esperou = 0;
        for _ in 0..paginas {
            let Some(mut achado) = self.busca_pag(&rota, &corpo, &mut esperou, parou) else {
                return false;
            };
            let total = achado["total_result_count"].as_u64().unwrap_or(0) as usize;
            let membros = achado
                .get_mut("members")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten();
            let pag: Vec<Value> = membros
                .map(|achado| {
                    achado
                        .get_mut("member")
                        .map(Value::take)
                        .unwrap_or_else(|| achado.take())
                })
                .collect();
            self.poe(leitura, &pag, scan);
            self.envia();
            let ultima = pag.len() < pagina || (total > 0 && self.lista.membros.len() >= total);
            match cursor(&pag) {
                Some(fim) if !ultima && corpo.get("after") != Some(&fim) => corpo["after"] = fim,
                _ => return true,
            }
        }
        true
    }

    fn busca_pag(
        &self,
        rota: &str,
        corpo: &Value,
        esperou: &mut usize,
        parou: &sinal,
    ) -> Option<Value> {
        loop {
            let resp = self.api.pede("POST", rota, Some(corpo), &**parou).ok()?;
            match resp.status {
                200 => return Some(resp.json.unwrap_or_default()),
                202 if *esperou < esperas => {
                    *esperou += 1;
                    self.diz("Indexando membros do servidor…");
                    dorme(demora(resp.corpo()), &**parou);
                }
                _ => return None,
            }
        }
    }

    fn le_autores(
        &mut self,
        leitura: &mut leitura,
        scan: &mut Option<scan>,
        parou: &sinal,
    ) -> Result<(), erro> {
        let acesso = leitura
            .acesso
            .take()
            .unwrap_or_else(|| le_acesso(&self.api, &leitura.id, parou));
        let uid = self.conta.as_ref().map(|conta| txt(conta, "id"));
        let canais: Vec<String> = ordena(&leitura.id, uid, &acesso)
            .into_iter()
            .filter(|canal| canal.escrito())
            .take(maxcanais)
            .map(|canal| canal.id.clone())
            .collect();
        for canal in canais {
            self.le_canal(leitura, &canal, scan, parou)?;
        }
        Ok(())
    }

    fn le_canal(
        &mut self,
        leitura: &leitura,
        canal: &str,
        scan: &mut Option<scan>,
        parou: &sinal,
    ) -> Result<(), erro> {
        let primeira = format!("/channels/{canal}/messages?limit={lote}");
        let mut rota = primeira.clone();
        for _ in 0..porcanal {
            let Ok(resp) = self.api.pede("GET", &rota, None, &**parou) else {
                break;
            };
            let msgs = match (resp.status, resp.json) {
                (200, Some(Value::Array(msgs))) => msgs,
                (401, _) => return Err(invalido.into()),
                _ => break,
            };
            let autores: Vec<Value> = msgs
                .iter()
                .filter_map(|msg| msg.get("author"))
                .map(|autor| json!({ "user": autor, "roles": [], "joined_at": null }))
                .collect();
            self.poe(leitura, &autores, scan);
            self.envia();
            match msgs.last() {
                Some(antiga) if msgs.len() >= lote => {
                    rota = format!("{primeira}&before={}", txt(antiga, "id"));
                }
                _ => break,
            }
        }
        Ok(())
    }
}

pub fn le_acesso(api: &api, gid: &str, parou: &sinal) -> acesso {
    let canais = le(api, &format!("/guilds/{gid}/channels"), parou);
    let cargos = le(api, &format!("/guilds/{gid}/roles"), parou);
    let eu = le(api, &format!("/users/@me/guilds/{gid}/member"), parou);
    let cargo = |cargo: &Value| (txt(cargo, "id").to_string(), bits(&cargo["permissions"]));
    acesso {
        canais: canais
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(canal::le)
            .collect(),
        cargos: cargos.as_array().into_iter().flatten().map(cargo).collect(),
        meus: textos(&eu["roles"]).into_iter().map(String::from).collect(),
    }
}

fn le(api: &api, rota: &str, parou: &sinal) -> Value {
    match api.pede("GET", rota, None, &**parou) {
        Ok(resp {
            status: 200,
            json: Some(corpo),
            ..
        }) => corpo,
        _ => Value::Null,
    }
}

fn demora(corpo: &Value) -> Duration {
    let valor = corpo["retry_after"].as_f64().unwrap_or(padrao);
    let segs = if valor > longa {
        valor / 1_000.0
    } else {
        valor
    };
    Duration::from_secs_f64(segs.clamp(0.5, 10.0))
}

fn cursor(pag: &[Value]) -> Option<Value> {
    pag.iter().rev().find_map(|membro| {
        let uid = membro["user"]["id"].as_str()?;
        let entrou = membro["joined_at"].as_str().and_then(ms).unwrap_or(0);
        Some(json!({ "user_id": uid, "guild_joined_at": entrou }))
    })
}
