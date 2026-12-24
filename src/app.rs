use crate::ipc::ipc;
use crate::motor::{self, ctx};
use crate::sync::trava;
use crate::win;
use serde::Serialize;
use serde_json::json;
use std::env;
use std::sync::mpsc;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::Window;
use wry::http::Request;
use wry::{WebView, WebViewBuilder, WebViewBuilderExtWindows as _};

const html: &str = include_str!(concat!(env!("OUT_DIR"), "/page.html"));
const flags: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

#[derive(Clone, Debug)]
pub enum ev {
    msg(String),
    js(String),
    fecha,
}

#[derive(Clone)]
pub struct tela {
    proxy: EventLoopProxy<ev>,
}

impl tela {
    pub fn manda(&self, ev: &impl Serialize) {
        let json = serde_json::to_string(ev).and_then(|json| serde_json::to_string(&json));
        if let Ok(json) = json {
            let js = format!("window.recebe && window.recebe(JSON.parse({json}))");
            let _ = self.proxy.send_event(ev::js(js));
        }
    }
}

pub fn roda() {
    let laco = EventLoopBuilder::<ev>::with_user_event().build();
    let janela = win::janela(&laco);
    let tela = tela {
        proxy: laco.create_proxy(),
    };
    let ctx = ctx::default();
    let (ordens, caixa) = mpsc::channel();
    motor::liga(caixa, tela.clone(), ctx.clone());

    let web = match monta(&janela, laco.create_proxy()) {
        Ok(web) => web,
        Err(e) => {
            janela.set_visible(false);
            return win::avisa(&format!("Não foi possível abrir o Scrapper.\n\nSe ele está numa pasta protegida, mova o Scrapper.exe para outra, como Documentos, e abra de novo.\n\nDetalhe: {e}"));
        }
    };
    let ipc = ipc::new(laco.create_proxy(), tela.clone(), ctx.clone(), ordens);

    laco.run(move |evento, _, fluxo| {
        *fluxo = ControlFlow::Wait;
        match evento {
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                tela.manda(&json!({ "type": "janela", "maxi": janela.is_maximized() }));
            }
            Event::UserEvent(ev::msg(msg)) => ipc.trata(&msg, &janela),
            Event::UserEvent(ev::js(js)) => {
                let _ = web.evaluate_script(&js);
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            }
            | Event::UserEvent(ev::fecha) => {
                janela.set_visible(false);
                salva(&ctx);
                *fluxo = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn monta(janela: &Window, proxy: EventLoopProxy<ev>) -> wry::Result<WebView> {
    let mut web = WebViewBuilder::new()
        .with_html(html)
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        .with_ipc_handler(move |msg: Request<String>| {
            let _ = proxy.send_event(ev::msg(msg.into_body()));
        });
    if env::var("SCRAPPER_DEMO").is_ok_and(|v| v != "0") {
        web = web.with_initialization_script("window.emdemo = true;");
    }
    if let Ok(porta) = env::var("SCRAPPER_DEBUG_PORT") {
        web = web.with_additional_browser_args(format!(
            "{flags} --remote-debugging-port={}",
            porta.trim()
        ));
    }
    web.build(janela)
}

fn salva(ctx: &ctx) {
    ctx.cache.salva();
    if let Some(leitor) = &trava(&ctx.sessao).leitor {
        leitor.salva_ritmo();
    }
}
