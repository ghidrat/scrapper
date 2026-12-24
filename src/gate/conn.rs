use super::zlib::zlib;
use super::{gerro, recusado};
use crate::discord::op;
use crate::discord::props::{idioma, origem, props};
use serde_json::{json, Value};
use std::io::ErrorKind;
use std::net::TcpStream;
use std::sync::Once;
use std::time::{Duration, Instant};
use tungstenite::client::{connect_with_config, IntoClientRequest};
use tungstenite::http::header;
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Error, Message, WebSocket};

const url: &str = "wss://gateway.discord.gg/?v=9&encoding=json&compress=zlib-stream";
const capaz: u64 = 22_525;
const desvios: u8 = 3;
const maxmsg: usize = 128 * 1024 * 1024;
const maxparte: usize = 64 * 1024 * 1024;

const leitura: Duration = Duration::from_millis(200);
const padrao: u64 = 41_250;
const limites: (u64, u64) = (5_000, 120_000);

pub struct pacote {
    pub op: Option<u64>,
    pub ev: String,
    pub dados: Value,
}

pub enum entrada {
    pacote(pacote),
    nada,
    fechou(Option<u16>, String),
    quebrou(String),
}

pub struct etapa {
    prazo: Duration,
    fechou: &'static str,
    quebrou: &'static str,
    venceu: &'static str,
}

const ola: etapa = etapa {
    prazo: Duration::from_secs(10),
    fechou: "Gateway fechou antes do Hello",
    quebrou: "Erro de leitura no Hello",
    venceu: "Tempo esgotado aguardando Hello do Gateway.",
};

pub const pronto: etapa = etapa {
    prazo: Duration::from_secs(20),
    fechou: "Gateway fechou durante READY",
    quebrou: "Erro aguardando READY",
    venceu: "Tempo esgotado aguardando READY do Gateway.",
};

pub struct conn {
    ws: WebSocket<MaybeTlsStream<TcpStream>>,
    zlib: zlib,
    seq: Option<u64>,
    pulso: Duration,
    bateu: Instant,
    ouviu: Instant,
    limite: Duration,
}

impl conn {
    pub fn abre(ua: &str) -> Result<Self, gerro> {
        cripto();
        let mut pedido = url
            .into_client_request()
            .map_err(|e| gerro::new(format!("Falha ao preparar requisição WebSocket: {e}")))?;
        let cabs = [
            (header::ORIGIN, origem),
            (header::USER_AGENT, ua),
            (header::ACCEPT_LANGUAGE, idioma),
        ];
        for (nome, v) in cabs {
            if let Ok(v) = v.parse() {
                pedido.headers_mut().insert(nome, v);
            }
        }
        let cfg = WebSocketConfig::default()
            .max_message_size(Some(maxmsg))
            .max_frame_size(Some(maxparte));
        let (ws, _) = connect_with_config(pedido, Some(cfg), desvios)
            .map_err(|e| gerro::new(format!("Falha ao conectar ao Gateway: {e}")))?;
        let mut conn = Self {
            ws,
            zlib: zlib::new(),
            seq: None,
            pulso: Duration::from_millis(padrao),
            bateu: Instant::now(),
            ouviu: Instant::now(),
            limite: Duration::ZERO,
        };
        conn.limita(leitura);
        Ok(conn)
    }

    pub fn aguarda<T>(
        &mut self,
        etapa: &etapa,
        parou: &dyn Fn() -> bool,
        mut trata: impl FnMut(&mut Self, pacote) -> Result<Option<T>, gerro>,
    ) -> Result<T, gerro> {
        let prazo = Instant::now() + etapa.prazo;
        while Instant::now() < prazo {
            if parou() {
                return Err(gerro::new("Conexão cancelada."));
            }
            self.pulsa();
            match self.recebe() {
                entrada::pacote(pacote) => {
                    if let Some(res) = trata(self, pacote)? {
                        return Ok(res);
                    }
                }
                entrada::nada => {}
                entrada::fechou(Some(recusado), motivo) => return Err(gerro::nega(&motivo)),
                entrada::fechou(codigo, motivo) => {
                    return Err(gerro {
                        codigo,
                        msg: format!("{} ({codigo:?}): {motivo}", etapa.fechou),
                    })
                }
                entrada::quebrou(e) => return Err(gerro::new(format!("{}: {e}", etapa.quebrou))),
            }
        }
        Err(gerro::new(etapa.venceu))
    }

    pub fn ola(&mut self, parou: &dyn Fn() -> bool) -> Result<(), gerro> {
        let ms = self.aguarda(&ola, parou, |_, pacote| {
            let ms = pacote.dados["heartbeat_interval"]
                .as_u64()
                .unwrap_or(padrao);
            Ok((pacote.op == Some(op::ola)).then_some(ms))
        })?;
        let (min, max) = limites;
        self.pulso = Duration::from_millis(ms.clamp(min, max));
        Ok(())
    }

    pub fn identifica(&mut self, token: &str, props: &props) -> Result<(), gerro> {
        self.envia(&json!({
            "op": op::identifica,
            "d": {
                "token": token,
                "capabilities": capaz,
                "properties": props.gate,
                "presence": { "status": "unknown", "since": 0, "activities": [], "afk": false },
                "compress": false,
                "client_state": { "guild_versions": {} }
            }
        }))
        .map_err(gerro::new)?;
        self.bateu = Instant::now();
        Ok(())
    }

    pub fn envia(&mut self, msg: &Value) -> Result<(), String> {
        self.ws
            .send(Message::text(msg.to_string()))
            .map_err(|e| format!("Falha ao enviar mensagem ao Gateway: {e}"))
    }

    pub fn recebe(&mut self) -> entrada {
        let msg = match self.ws.read() {
            Ok(msg) => msg,
            Err(Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                return entrada::nada
            }
            Err(Error::ConnectionClosed | Error::AlreadyClosed) => {
                return entrada::fechou(None, "conexão encerrada".to_string())
            }
            Err(e) => return entrada::quebrou(e.to_string()),
        };
        self.ouviu = Instant::now();
        match msg {
            Message::Text(texto) => self.decifra(texto.as_bytes()),
            Message::Binary(parte) => match self.zlib.junta(&parte) {
                Ok(Some(texto)) => self.decifra(&texto),
                Ok(None) => entrada::nada,
                Err(e) => entrada::quebrou(format!("Falha ao descomprimir zlib-stream: {e}")),
            },
            Message::Ping(msg) => {
                let _ = self.ws.send(Message::Pong(msg));
                entrada::nada
            }
            Message::Close(parte) => {
                let (codigo, motivo) = parte
                    .map(|parte| (Some(parte.code.into()), parte.reason.to_string()))
                    .unwrap_or_default();
                entrada::fechou(codigo, motivo)
            }
            _ => entrada::nada,
        }
    }

    pub fn pulsa(&mut self) {
        if self.hora() {
            self.bate();
        }
    }

    pub fn bate(&mut self) {
        if self
            .envia(&json!({ "op": op::batida, "d": self.seq }))
            .is_ok()
        {
            self.bateu = Instant::now();
        }
    }

    pub fn mudo(&self) -> bool {
        self.hora() && self.ouviu < self.bateu
    }

    pub fn limita(&mut self, tempo: Duration) {
        if self.limite == tempo {
            return;
        }
        self.limite = tempo;
        let _ = match self.ws.get_ref() {
            MaybeTlsStream::Plain(fluxo) => fluxo.set_read_timeout(Some(tempo)),
            MaybeTlsStream::Rustls(fluxo) => fluxo.get_ref().set_read_timeout(Some(tempo)),
            _ => Ok(()),
        };
    }

    fn hora(&self) -> bool {
        self.bateu.elapsed() >= self.pulso
    }

    fn decifra(&mut self, texto: &[u8]) -> entrada {
        let mut msg: Value = match serde_json::from_slice(texto) {
            Ok(msg) => msg,
            Err(e) => return entrada::quebrou(format!("Mensagem ilegível do Gateway: {e}")),
        };
        self.seq = msg["s"].as_u64().or(self.seq);
        entrada::pacote(pacote {
            op: msg["op"].as_u64(),
            ev: msg["t"].as_str().unwrap_or("").to_string(),
            dados: msg.get_mut("d").map(Value::take).unwrap_or_default(),
        })
    }
}

impl Drop for conn {
    fn drop(&mut self) {
        let _ = self.ws.close(None);
    }
}

#[allow(deprecated)]
fn cripto() {
    static uma: Once = Once::new();
    uma.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}
