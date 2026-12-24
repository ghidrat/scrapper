use super::props::{idioma, origem, props};
use super::txt;
use serde_json::Value;
use std::thread;
use std::time::Duration;

const base: &str = "https://discord.com/api/v9";
const prazo: Duration = Duration::from_secs(60);
const ociosas: usize = 8;

const maxpausa: Duration = Duration::from_secs(60);
const folga: Duration = Duration::from_millis(150);
const teto: u32 = 8;
const tentativas: u32 = 3;
const intervalo: Duration = Duration::from_millis(400);

pub const cancelado: &str = "__canceled__";
pub const invalido: &str = "Token inválido ou expirado (401).";

#[derive(Clone)]
pub struct api {
    agente: ureq::Agent,
    token: String,
    props: props,
}

pub struct resp {
    pub status: u16,
    pub json: Option<Value>,
    pub pausa: Option<Duration>,
}

impl api {
    pub fn new() -> Self {
        let cfg = ureq::Agent::config_builder()
            .timeout_global(Some(prazo))
            .http_status_as_error(false)
            .max_idle_connections_per_host(ociosas)
            .build();
        Self {
            agente: ureq::Agent::new_with_config(cfg),
            token: String::new(),
            props: props::padrao(),
        }
    }

    pub fn com(&self, token: String, props: props) -> Self {
        Self {
            agente: self.agente.clone(),
            token,
            props,
        }
    }

    pub fn envia(&self, metodo: &str, rota: &str, corpo: Option<&Value>) -> Result<resp, String> {
        let rede = |e: ureq::Error| format!("Falha de rede: {e}");
        let pedido = self
            .monta(metodo, rota, corpo)
            .map_err(|e| format!("Requisição inválida: {e}"))?;
        let mut resp = self.agente.run(pedido).map_err(rede)?;
        let status = resp.status().as_u16();
        let cab = |nome: &str| {
            resp.headers()
                .get(nome)?
                .to_str()
                .ok()?
                .trim()
                .parse::<f64>()
                .ok()
        };
        let depois = cab("retry-after");
        let volta =
            cab("x-ratelimit-reset-after").filter(|_| cab("x-ratelimit-remaining") == Some(0.0));
        let json: Option<Value> =
            serde_json::from_str(&resp.body_mut().read_to_string().map_err(rede)?).ok();

        let pausa = if status == 429 {
            json.as_ref()
                .and_then(|corpo| corpo["retry_after"].as_f64())
                .or(depois)
        } else {
            volta
        };
        Ok(resp {
            status,
            json,
            pausa: pausa.and_then(|segs| Duration::try_from_secs_f64(segs).ok()),
        })
    }

    pub fn pede(
        &self,
        metodo: &str,
        rota: &str,
        corpo: Option<&Value>,
        parou: &dyn Fn() -> bool,
    ) -> Result<resp, String> {
        let mut recusas = 0;
        let mut falhas = 0;
        while !parou() {
            match self.envia(metodo, rota, corpo) {
                Ok(resp) => match resp.pausa.filter(|pausa| *pausa <= maxpausa) {
                    Some(pausa) if resp.status == 429 && recusas < teto => {
                        recusas += 1;
                        dorme(pausa + folga, parou);
                    }
                    _ => return Ok(resp),
                },
                Err(e) if falhas == tentativas => return Err(e),
                Err(_) => {
                    falhas += 1;
                    dorme(intervalo * falhas, parou);
                }
            }
        }
        Err(cancelado.to_string())
    }

    fn monta(
        &self,
        metodo: &str,
        rota: &str,
        corpo: Option<&Value>,
    ) -> ureq::http::Result<ureq::http::Request<String>> {
        let mut pedido = ureq::http::Request::builder()
            .method(metodo)
            .uri(format!("{base}{rota}"))
            .header("User-Agent", &self.props.ua)
            .header("Accept", "*/*")
            .header("Accept-Language", idioma)
            .header("Origin", origem)
            .header("Referer", "https://discord.com/channels/@me")
            .header("X-Discord-Locale", "pt-BR")
            .header("X-Super-Properties", &self.props.codigo);
        if !self.token.is_empty() {
            pedido = pedido.header("Authorization", &self.token);
        }
        if corpo.is_some() {
            pedido = pedido.header("Content-Type", "application/json");
        }
        pedido.body(corpo.map(Value::to_string).unwrap_or_default())
    }
}

impl resp {
    pub fn corpo(&self) -> &Value {
        self.json.as_ref().unwrap_or(&Value::Null)
    }

    pub fn msg(&self) -> String {
        match (
            txt(self.corpo(), "message"),
            self.corpo()["code"].as_i64().unwrap_or(0),
        ) {
            ("", _) => format!("HTTP {}", self.status),
            (msg, 0) => msg.to_string(),
            (msg, codigo) => format!("{msg} (código {codigo})"),
        }
    }
}

pub fn dorme(tempo: Duration, parou: &dyn Fn() -> bool) {
    let passo = Duration::from_millis(50);
    let mut resta = tempo;
    while resta > Duration::ZERO && !parou() {
        thread::sleep(resta.min(passo));
        resta = resta.saturating_sub(passo);
    }
}
