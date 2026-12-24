use crate::coleta::{evento, eventos};
use crate::discord::rest::{api, dorme, invalido, resp};
use crate::gate::sinal;
use crate::sync::juntos;
use serde_json::Value;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const pagina: usize = 1_000;
const folga: Duration = Duration::from_millis(50);

pub fn le_bot(api: api, gids: Vec<String>, parou: sinal) -> eventos {
    let (envia, recebe) = mpsc::channel();
    thread::spawn(move || {
        juntos(&gids, |i, gid| {
            let manda = |ev| {
                let _ = envia.send((i, ev));
            };
            manda(
                match paginas(&api, gid, &parou, |pag| manda(evento::membros(pag))) {
                    Ok(total) => evento::fim {
                        via: "members",
                        total,
                    },
                    Err(msg) => evento::falha(msg.into()),
                },
            );
        });
    });
    recebe
}

fn paginas(
    api: &api,
    gid: &str,
    parou: &sinal,
    chegou: impl Fn(Vec<Value>),
) -> Result<usize, String> {
    let primeira = format!("/guilds/{gid}/members?limit={pagina}");
    let mut rota = primeira.clone();
    let mut cursor: Option<String> = None;
    let mut total = 0;
    loop {
        let resp = api.pede("GET", &rota, None, &**parou)?;
        let pausa = resp.pausa;
        let (membros, prox) = le(resp, cursor.as_deref())?;
        total += membros.len();
        chegou(membros);
        let Some(prox) = prox else { return Ok(total) };
        rota = format!("{primeira}&after={prox}");
        cursor = Some(prox);
        if let Some(pausa) = pausa {
            dorme(pausa + folga, &**parou);
        }
    }
}

fn le(resp: resp, cursor: Option<&str>) -> Result<(Vec<Value>, Option<String>), String> {
    match resp.status {
        200 => {}
        400 | 403 | 404 => {
            return Err(
                "O bot não tem permissão para listar membros (verifique a intent GUILD_MEMBERS)."
                    .to_string(),
            )
        }
        401 => return Err(invalido.to_string()),
        _ => return Err(resp.msg()),
    }
    let membros = match resp.json {
        Some(Value::Array(membros)) => membros,
        _ => Vec::new(),
    };
    let ultimo = membros
        .iter()
        .rev()
        .find_map(|membro| membro["user"]["id"].as_str());
    let prox = ultimo
        .filter(|id| membros.len() >= pagina && Some(*id) != cursor)
        .map(String::from);
    Ok((membros, prox))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn pag(membros: usize) -> resp {
        let membros = (1..=membros)
            .map(|id| json!({ "user": { "id": id.to_string() } }))
            .collect();
        resp {
            status: 200,
            json: Some(membros),
            pausa: None,
        }
    }

    #[test]
    fn paginas() {
        let prox = |membros: usize, cursor: Option<&str>| le(pag(membros), cursor).unwrap().1;
        assert_eq!(le(pag(1_000), None).unwrap().0.len(), 1_000);
        assert_eq!(prox(1_000, None).as_deref(), Some("1000"));
        assert_eq!(prox(999, None), None);
        assert_eq!(prox(0, Some("1000")), None);
        assert_eq!(prox(1_000, Some("1000")), None);
    }

    #[test]
    fn recusas() {
        for status in [400, 401, 403, 404, 500] {
            assert!(le(
                resp {
                    status,
                    json: None,
                    pausa: None
                },
                None
            )
            .is_err());
        }
    }
}
