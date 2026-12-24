#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod coleta;
mod disco;
mod discord;
mod gate;
mod ipc;
mod motor;
mod perfis;
mod sync;
mod tempo;
mod win;

const site: &str = "https://developer.microsoft.com/microsoft-edge/webview2/consumer/";
const falta: &str = "O Scrapper precisa do WebView2, um componente gratuito da Microsoft, e ele não está neste computador.\n\nAbrir a página de download?";

fn main() {
    if wry::webview_version().is_ok() {
        app::roda();
    } else if win::pergunta(falta) {
        win::abre(site);
    }
}
