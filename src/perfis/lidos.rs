use crate::disco::{pasta, troca};
use crate::discord::txt;
use crate::sync::trava;
use crate::tempo::segs;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

const validade: u64 = 7 * 86_400;
const maximo: usize = 50_000;
const locais: [&str; 7] = [
    "nick",
    "joined_at",
    "boosting_since",
    "roles",
    "role_count",
    "avatar_url",
    "display_name",
];

type mapa = HashMap<String, Vec<lido>>;

pub struct cache {
    arq: PathBuf,
    lidos: Mutex<lidos>,
    salvando: Mutex<()>,
}

#[derive(Default)]
struct lidos {
    mapa: mapa,
    mudou: bool,
}

#[derive(Clone)]
struct lido {
    gid: String,
    hora: u64,
    geral: bool,
    campos: Arc<Value>,
}

#[derive(Serialize)]
struct linha<'a> {
    ts: u64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    any: bool,
    p: &'a Value,
}

impl lido {
    fn vale(&self, agora: u64) -> bool {
        agora.saturating_sub(self.hora) <= validade
    }
}

impl cache {
    pub fn abre() -> Arc<Self> {
        let cache = Arc::new(Self::em(pasta().join("scrapper_cache.json")));
        let outro = cache.clone();
        let (travou, pronto) = mpsc::channel();
        thread::spawn(move || {
            let mut lidos = trava(&outro.lidos);
            let _ = travou.send(());
            lidos.mapa = carrega(&outro.arq).unwrap_or_default();
        });
        let _ = pronto.recv();
        cache
    }

    fn em(arq: PathBuf) -> Self {
        Self {
            arq,
            lidos: Mutex::default(),
            salvando: Mutex::default(),
        }
    }

    pub fn acha(&self, gid: &str, membro: &Value) -> Option<Value> {
        let lidos = trava(&self.lidos);
        let agora = segs();
        let aqui = |l: &lido| l.gid == gid;
        let boost = !membro["boosting_since"].is_null();
        let sabe = |l: &lido| {
            let tem = |campo: &str| l.campos.get(campo).is_some();
            tem("premium_guild_since") || (aqui(l) && tem("boosting_since"))
        };
        let dele = lidos.mapa.get(txt(membro, "id"))?;
        let servem = || dele.iter().filter(|l| l.vale(agora) && (!boost || sabe(l)));
        let l = servem()
            .find(|l| aqui(l))
            .or_else(|| servem().filter(|l| l.geral).max_by_key(|l| l.hora))?;

        let mut campos = Value::clone(&l.campos);
        let listado = !membro["joined_at"].is_null();
        if listado || !aqui(l) {
            if let Some(mapa) = campos.as_object_mut() {
                mapa.retain(|nome, _| !locais.contains(&nome.as_str()));
            }
        }
        Some(campos)
    }

    pub fn hora(&self, gid: &str, uid: &str) -> Option<u64> {
        self.ultima(gid, uid).map(|l| l.hora)
    }

    pub fn desde(&self, desde: u64, gid: &str, uid: &str) -> Option<Arc<Value>> {
        self.ultima(gid, uid)
            .filter(|l| l.hora >= desde)
            .map(|l| l.campos)
    }

    pub fn guarda(&self, gid: &str, uid: &str, geral: bool, campos: Arc<Value>) {
        let mut lidos = trava(&self.lidos);
        lidos.mudou = true;
        let dele = lidos.mapa.entry(uid.to_string()).or_default();
        dele.retain(|l| l.gid != gid);
        dele.push(lido {
            gid: gid.to_string(),
            hora: segs(),
            geral,
            campos,
        });
    }

    pub fn limpa(&self) {
        let _salvando = trava(&self.salvando);
        *trava(&self.lidos) = lidos::default();
        let _ = fs::remove_file(&self.arq);
    }

    pub fn salva(&self) {
        let _salvando = trava(&self.salvando);
        let Some(mut lidos) = self.pendente() else {
            return;
        };
        if lidos.len() > maximo {
            lidos.sort_unstable_by_key(|(_, l)| Reverse(l.hora));
            lidos.truncate(maximo);
        }
        if grava(&self.arq, &lidos).is_err() {
            trava(&self.lidos).mudou = true;
        }
    }

    fn ultima(&self, gid: &str, uid: &str) -> Option<lido> {
        trava(&self.lidos)
            .mapa
            .get(uid)?
            .iter()
            .find(|l| l.gid == gid)
            .cloned()
    }

    fn pendente(&self) -> Option<Vec<(String, lido)>> {
        let mut lidos = trava(&self.lidos);
        if !std::mem::take(&mut lidos.mudou) {
            return None;
        }
        let agora = segs();
        let dele = |(uid, dele): (&String, &Vec<lido>)| {
            let validas = dele.iter().filter(|l| l.vale(agora));
            validas
                .map(|l| (uid.clone(), l.clone()))
                .collect::<Vec<_>>()
        };
        Some(lidos.mapa.iter().flat_map(dele).collect())
    }
}

fn carrega(arq: &Path) -> Option<mapa> {
    let Value::Object(salvos) = serde_json::from_slice(&fs::read(arq).ok()?).ok()? else {
        return None;
    };
    let agora = segs();
    let mut mapa = mapa::new();
    for (chave, mut item) in salvos {
        let Some((gid, uid)) = chave.split_once(':') else {
            continue;
        };
        let Some(campos) = item.get_mut("p").map(Value::take) else {
            continue;
        };
        let l = lido {
            gid: gid.to_string(),
            hora: item["ts"].as_u64().unwrap_or(0),
            geral: item["any"] == true,
            campos: Arc::new(campos),
        };
        if l.vale(agora) {
            mapa.entry(uid.to_string()).or_default().push(l);
        }
    }
    Some(mapa)
}

fn grava(arq: &Path, lidos: &[(String, lido)]) -> io::Result<()> {
    troca(arq, |saida| {
        let mut json = serde_json::Serializer::new(saida);
        let mut itens = json.serialize_map(Some(lidos.len()))?;
        for (
            uid,
            lido {
                gid,
                hora,
                geral,
                campos,
            },
        ) in lidos
        {
            let linha = linha {
                ts: *hora,
                any: *geral,
                p: campos,
            };
            itens.serialize_entry(&format!("{gid}:{uid}"), &linha)?;
        }
        Ok(itens.end()?)
    })
}

pub fn geral(perfil: &Value) -> bool {
    let dela = perfil["guild_badges"]
        .as_array()
        .is_some_and(|badges| !badges.is_empty());
    let mostra = !perfil["premium_guild_since"].is_null();
    let aqui = !perfil["guild_member"]["premium_since"].is_null();
    !dela && (mostra || !aqui)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::discord::junta;
    use crate::discord::membro::membro;
    use crate::discord::perfil::campos;
    use serde_json::json;

    const ana: &str = "175928847299117063";

    fn cache(nome: &str) -> cache {
        let arq = std::env::temp_dir().join(format!("scrapper-{nome}-{}.json", std::process::id()));
        let _ = fs::remove_file(&arq);
        cache::em(arq)
    }

    fn reabre(cache: &cache) -> cache {
        let outro = cache::em(cache.arq.clone());
        trava(&outro.lidos).mapa = carrega(&outro.arq).unwrap();
        outro
    }

    fn par(guild: &str, boost: bool, publico: bool) -> (Value, Value) {
        let user = json!({
            "id": ana, "username": "ana", "global_name": "Ana", "discriminator": "0",
            "avatar": "a_1", "banner": "b1", "public_flags": 64, "accent_color": 255
        });
        let desde = boost.then_some("2024-03-01T00:00:00.000000+00:00");
        let nitro = json!([{ "id": "premium", "description": "Assinante", "icon": "x" }]);
        let mut m = json!({
            "nick": format!("Ana de {guild}"), "avatar": format!("foto{guild}"), "roles": [guild, "9"],
            "joined_at": format!("202{guild}-01-01T00:00:00.000000+00:00"), "premium_since": desde
        });
        let perfil = json!({
            "user": user, "guild_member": m, "guild_badges": [],
            "badges": if publico { nitro } else { Value::Null },
            "premium_since": "2023-01-01T00:00:00.000000+00:00",
            "premium_guild_since": desde, "legacy_username": "Ana#1234",
            "user_profile": { "bio": "oi", "pronouns": "ela" },
            "connected_accounts": [{ "type": "steam", "name": "ana" }]
        });
        m["user"] = user;
        (membro(&m, guild, None).unwrap(), perfil)
    }

    #[test]
    fn serve_em_todas() {
        for (boost, publico) in [(false, true), (true, true), (true, false), (false, false)] {
            let cache = cache("any");
            let (_, perfil) = par("1", boost, publico);
            assert!(geral(&perfil));
            cache.guarda("1", ana, true, Arc::new(campos(&perfil, "1")));

            let (m, perfil) = par("2", boost, publico);
            let mut la = m.clone();
            junta(&mut la, &campos(&perfil, "2"));
            let mut reuso = m.clone();
            junta(&mut reuso, &cache.acha("2", &m).unwrap());
            assert_eq!(reuso, la);
            assert_eq!(
                (&reuso["nick"], &reuso["enriched"]),
                (&json!("Ana de 2"), &json!(true))
            );
        }
    }

    #[test]
    fn lista_vence() {
        let cache = cache("old");
        let (antes, perfil) = par("1", true, true);
        cache.guarda("1", ana, true, Arc::new(campos(&perfil, "1")));

        let mut lista = antes.clone();
        junta(
            &mut lista,
            &json!({ "nick": "Nova", "display_name": "Nova", "boosting_since": null, "roles": [] }),
        );
        let perfil = cache.acha("1", &lista).unwrap();
        junta(&mut lista, &perfil);
        assert_eq!(
            (&lista["nick"], &lista["display_name"]),
            (&json!("Nova"), &json!("Nova"))
        );
        assert!(
            lista["boosting_since"].is_null()
                && lista["roles"] == json!([])
                && lista["enriched"] == true
        );

        let mut visto = antes.clone();
        junta(
            &mut visto,
            &json!({ "joined_at": null, "nick": null, "roles": [] }),
        );
        let perfil = cache.acha("1", &visto).unwrap();
        junta(&mut visto, &perfil);
        assert_eq!(visto["nick"], antes["nick"]);
        assert_eq!(visto["joined_at"], antes["joined_at"]);
    }

    #[test]
    fn boost_novo() {
        let cache = cache("new-boost");
        let (_, sem) = par("1", false, true);
        cache.guarda("1", ana, true, Arc::new(campos(&sem, "1")));
        assert!(cache.acha("1", &par("1", true, true).0).is_none());
        assert!(cache.acha("1", &par("1", false, true).0).is_some());
    }

    #[test]
    fn badge_da_guild() {
        let (m, mut perfil) = par("1", false, true);
        perfil["guild_badges"] =
            json!([{ "id": "da_casa", "description": "Da casa", "icon": "y" }]);
        assert!(!geral(&perfil));

        let cache = cache("guild");
        cache.guarda("1", ana, false, Arc::new(campos(&perfil, "1")));
        assert!(cache.acha("1", &m).is_some());
        assert!(cache.acha("2", &m).is_none());
    }

    #[test]
    fn boost_de_outra() {
        let (_, mut so_la) = par("1", true, false);
        so_la["premium_guild_since"] = Value::Null;
        assert!(!geral(&so_la));

        let cache = cache("boost");
        let (_, sem) = par("1", false, true);
        cache.guarda("1", ana, true, Arc::new(campos(&sem, "1")));
        assert!(cache.acha("2", &par("2", true, true).0).is_none());
        assert!(cache.acha("2", &par("2", false, true).0).is_some());
    }

    #[test]
    fn no_disco() {
        let cache = cache("disk");
        let agora = segs();
        let salvos = json!({
            "1:10": { "ts": agora - 60, "p": { "id": "10", "bio": "oi" } },
            "1:11": { "ts": agora - validade - 60, "p": { "id": "11" } },
            "torto": 1
        });
        fs::write(&cache.arq, salvos.to_string()).unwrap();
        let cache = reabre(&cache);
        cache.guarda(
            "1",
            "12",
            true,
            Arc::new(json!({ "id": "12", "nick": "x", "bio": "é \"assim\"" })),
        );
        cache.salva();

        let outro = reabre(&cache);
        assert_eq!(
            outro.acha("1", &json!({ "id": "10" })),
            Some(json!({ "id": "10", "bio": "oi" }))
        );
        assert_eq!(outro.acha("2", &json!({ "id": "10" })), None);
        assert_eq!(outro.acha("1", &json!({ "id": "11" })), None);
        assert_eq!(
            outro.acha("2", &json!({ "id": "12" })),
            Some(json!({ "id": "12", "bio": "é \"assim\"" }))
        );

        outro.limpa();
        assert!(!outro.arq.exists());
        assert!(outro.acha("1", &json!({ "id": "10" })).is_none());
    }
}
