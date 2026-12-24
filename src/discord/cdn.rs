use super::{cheio, hora, txt};
use serde_json::Value;

const base: &str = "https://cdn.discordapp.com";

pub fn animado(hash: &str) -> bool {
    hash.starts_with("a_")
}

pub fn icone(gid: &str, hash: &str) -> String {
    img(&format!("icons/{gid}"), hash, 128)
}

fn avatar(uid: &str, hash: &str) -> String {
    img(&format!("avatars/{uid}"), hash, 160)
}

pub fn avatar_hd(uid: &str, hash: &str) -> String {
    img(&format!("avatars/{uid}"), hash, 4096)
}

pub fn local(gid: &str, uid: &str, hash: &str) -> String {
    img(&format!("guilds/{gid}/users/{uid}/avatars"), hash, 160)
}

pub fn banner(uid: &str, hash: &str) -> String {
    img(&format!("banners/{uid}"), hash, 600)
}

pub fn banner_hd(uid: &str, hash: &str) -> String {
    img(&format!("banners/{uid}"), hash, 4096)
}

pub fn rosto(user: &Value, membro: &Value, gid: &str) -> String {
    match cheio(membro, "avatar") {
        Some(hash) => local(gid, txt(user, "id"), hash),
        None => foto(user),
    }
}

pub fn foto(user: &Value) -> String {
    let uid = txt(user, "id");
    match cheio(user, "avatar") {
        Some(hash) => avatar(uid, hash),
        None => padrao(uid, txt(user, "discriminator")),
    }
}

fn padrao(uid: &str, tag: &str) -> String {
    let i = match tag.parse::<u64>() {
        Ok(n) if n > 0 => n % 5,
        _ => hora(uid).unwrap_or(0) % 6,
    };
    format!("{base}/embed/avatars/{i}.png")
}

fn img(rota: &str, hash: &str, tam: u32) -> String {
    let ext = if animado(hash) { "gif" } else { "png" };
    format!("{base}/{rota}/{hash}.{ext}?size={tam}")
}
