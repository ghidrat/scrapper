use std::sync::atomic::{AtomicU64, Ordering};

pub const evento: u64 = 0;
pub const batida: u64 = 1;
pub const identifica: u64 = 2;
pub const reconecta: u64 = 7;
pub const membros: u64 = 8;
pub const invalida: u64 = 9;
pub const ola: u64 = 10;
pub const assina: u64 = 14;
pub const assinam: u64 = 37;

static prox: AtomicU64 = AtomicU64::new(1);

pub fn nonce(letra: &str) -> String {
    format!("{letra}{}", prox.fetch_add(1, Ordering::Relaxed))
}
