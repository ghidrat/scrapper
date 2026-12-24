use super::{cheio, junta};
use base64::prelude::{Engine, BASE64_STANDARD};
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::Duration;

pub const origem: &str = "https://discord.com";
pub const idioma: &str = "pt-BR,pt;q=0.9,en-US;q=0.8,en;q=0.7";

const fonte: &str = "https://cordapi.dolfi.es/api/v2/properties/web?release_channel=stable";
const prazo: Duration = Duration::from_secs(4);

const navegador: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/160.0.0.0 Safari/537.36";
const versao: &str = "160.0.0.0";
const build: u64 = 698_700;

const mascara: u128 = 0xf << 76 | 0b11 << 62;
const v4: u128 = 0x4 << 76 | 0b10 << 62;
const mods: u128 = 0x0080_1010_0810_0800_2081_0040_0100_0800;

#[derive(Clone, Debug)]
pub struct props {
    pub ua: String,
    pub codigo: String,
    pub gate: Value,
}

impl props {
    pub fn busca() -> Self {
        Self::atual().unwrap_or_else(Self::padrao)
    }

    pub fn padrao() -> Self {
        let dados = json!({
            "os": "Windows",
            "browser": "Chrome",
            "device": "",
            "system_locale": "pt-BR",
            "browser_user_agent": navegador,
            "browser_version": versao,
            "os_version": "10",
            "referrer": "",
            "referring_domain": "",
            "referrer_current": "",
            "referring_domain_current": "",
            "release_channel": "stable",
            "client_build_number": build,
            "client_event_source": null,
            "has_client_mods": false,
            "client_launch_id": formata(uuid()),
            "launch_signature": formata(uuid() & !mods),
            "client_heartbeat_session_id": formata(uuid()),
            "client_app_state": "unfocused",
        });
        let mut gate = dados.clone();
        gate["is_fast_connect"] = json!(false);
        gate["gateway_connect_reasons"] = json!("AppSkeleton");
        Self {
            ua: navegador.to_string(),
            codigo: codifica(&dados),
            gate,
        }
    }

    fn atual() -> Option<Self> {
        let cfg = ureq::Agent::config_builder()
            .timeout_global(Some(prazo))
            .http_status_as_error(false)
            .build();
        let pedido = ureq::http::Request::builder()
            .method("POST")
            .uri(fonte)
            .header("User-Agent", navegador)
            .header("Accept", "application/json")
            .body(String::new())
            .ok()?;
        let mut resp = ureq::Agent::new_with_config(cfg).run(pedido).ok()?;
        if resp.status().as_u16() != 200 {
            return None;
        }
        let json: Value = serde_json::from_str(&resp.body_mut().read_to_string().ok()?).ok()?;
        let dados = Some(&json["properties"]).filter(|dados| dados.is_object())?;
        let mut gate = dados.clone();
        junta(&mut gate, &json["extra_gateway_properties"]);
        Some(Self {
            ua: cheio(dados, "browser_user_agent")
                .unwrap_or(navegador)
                .to_string(),
            codigo: cheio(&json, "encoded").map_or_else(|| codifica(dados), String::from),
            gate,
        })
    }
}

fn codifica(dados: &Value) -> String {
    BASE64_STANDARD.encode(dados.to_string())
}

fn uuid() -> u128 {
    let parte = || u128::from(RandomState::new().build_hasher().finish());
    (parte() << 64 | parte()) & !mascara | v4
}

fn formata(id: u128) -> String {
    let hex = format!("{id:032x}");
    [
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..],
    ]
    .join("-")
}
