use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::slice;
use tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use tao::event_loop::EventLoop;
use tao::platform::windows::{
    IconExtWindows as _, WindowBuilderExtWindows as _, WindowExtWindows as _,
};
use tao::window::{Icon, Theme, Window, WindowBuilder};
use windows_sys::w;
use windows_sys::Win32::Foundation::GlobalFree;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows_sys::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MessageBoxW, IDYES, MB_ICONWARNING, MB_OK, MB_YESNO, SM_CXICON, SM_CXSMICON,
    SW_SHOWNORMAL,
};

const tamanho: LogicalSize<f64> = LogicalSize::new(1260.0, 820.0);
const minimo: LogicalSize<f64> = LogicalSize::new(1000.0, 640.0);
const borda: u32 = 0x0029_2323;

pub fn janela<T>(laco: &EventLoop<T>) -> Window {
    let janela = WindowBuilder::new()
        .with_title("Scrapper")
        .with_decorations(false)
        .with_theme(Some(Theme::Dark))
        .with_inner_size(tamanho)
        .with_min_inner_size(minimo)
        .with_window_icon(icone(SM_CXSMICON))
        .with_taskbar_icon(icone(SM_CXICON))
        .build(laco)
        .expect("janela");
    centra(&janela);
    atributo(&janela, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND as u32);
    atributo(&janela, DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
    atributo(&janela, DWMWA_BORDER_COLOR, borda);
    janela
}

fn icone(medida: i32) -> Option<Icon> {
    let lado = unsafe { GetSystemMetrics(medida) } as u32;
    Icon::from_resource(1, Some(PhysicalSize::new(lado, lado))).ok()
}

fn centra(janela: &Window) {
    let Some(monitor) = janela.current_monitor() else {
        return;
    };
    let (origem, area, tam) = (monitor.position(), monitor.size(), janela.outer_size());
    let meio =
        |origem: i32, area: u32, tam: u32| (origem + (area as i32 - tam as i32) / 2).max(origem);
    janela.set_outer_position(PhysicalPosition::new(
        meio(origem.x, area.width, tam.width),
        meio(origem.y, area.height, tam.height),
    ));
}

fn atributo(janela: &Window, qual: i32, valor: u32) {
    unsafe {
        DwmSetWindowAttribute(
            janela.hwnd() as _,
            qual as u32,
            (&raw const valor).cast(),
            size_of::<u32>() as u32,
        );
    }
}

pub fn avisa(msg: &str) {
    caixa(msg, MB_OK);
}

pub fn pergunta(msg: &str) -> bool {
    caixa(msg, MB_YESNO) == IDYES
}

fn caixa(msg: &str, botoes: u32) -> i32 {
    let msg = utf16(msg);
    unsafe {
        MessageBoxW(
            null_mut(),
            msg.as_ptr(),
            w!("Scrapper"),
            botoes | MB_ICONWARNING,
        )
    }
}

pub fn abre(alvo: impl AsRef<OsStr>) {
    let alvo = utf16(alvo);
    unsafe {
        ShellExecuteW(
            null_mut(),
            w!("open"),
            alvo.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

struct clip {}

impl clip {
    fn abre() -> Option<Self> {
        (unsafe { OpenClipboard(null_mut()) } != 0).then_some(Self {})
    }
}

impl Drop for clip {
    fn drop(&mut self) {
        unsafe { CloseClipboard() };
    }
}

pub fn copia(texto: &str) {
    let Some(_clip) = clip::abre() else { return };
    let texto = utf16(texto);
    unsafe {
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, size_of_val(texto.as_slice()));
        if mem.is_null() {
            return;
        }
        let alvo = GlobalLock(mem).cast::<u16>();
        if alvo.is_null() {
            GlobalFree(mem);
            return;
        }
        copy_nonoverlapping(texto.as_ptr(), alvo, texto.len());
        GlobalUnlock(mem);
        SetClipboardData(CF_UNICODETEXT.into(), mem);
    }
}

pub fn cola() -> String {
    let Some(_clip) = clip::abre() else {
        return String::new();
    };
    unsafe {
        let mem = GetClipboardData(CF_UNICODETEXT.into());
        if mem.is_null() {
            return String::new();
        }
        let origem = GlobalLock(mem).cast::<u16>();
        if origem.is_null() {
            return String::new();
        }
        let tam = (0..).take_while(|&i| *origem.add(i) != 0).count();
        let texto = String::from_utf16_lossy(slice::from_raw_parts(origem, tam));
        GlobalUnlock(mem);
        texto
    }
}

fn utf16(texto: impl AsRef<OsStr>) -> Vec<u16> {
    texto.as_ref().encode_wide().chain([0]).collect()
}
