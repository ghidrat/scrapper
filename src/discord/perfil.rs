use super::badges::{self, badge};
use super::membro::tag;
use super::{cdn, cheio, junta, txt};
use crate::tempo::{agora, ms};
use serde_json::{json, Map, Value};

const maxconn: usize = 12;

pub fn campos(perfil: &Value, gid: &str) -> Value {
    let mut ficha = ficha::default();
    ficha.poe("enriched", true);
    ficha.poe("private_profile", privado(perfil));
    ficha.poe_se("id", cheio(&perfil["user"], "id"));
    ficha.conta(perfil);
    ficha.membro(perfil, gid);
    ficha.conexoes(perfil);
    let mut ficha = Value::Object(ficha.mapa);
    junta(&mut ficha, &badges::campos(visiveis(perfil), deduz(perfil)));
    ficha
}

fn privado(perfil: &Value) -> bool {
    perfil["private"] == true || !perfil["badges"].is_array()
}

#[derive(Default)]
struct ficha {
    mapa: Map<String, Value>,
}

impl ficha {
    fn poe(&mut self, chave: &str, v: impl Into<Value>) {
        self.mapa.insert(chave.to_string(), v.into());
    }

    fn poe_se(&mut self, chave: &str, v: Option<impl Into<Value>>) {
        if let Some(v) = v {
            self.poe(chave, v);
        }
    }

    fn conta(&mut self, perfil: &Value) {
        let user = &perfil["user"];
        let uid = txt(user, "id");
        self.poe("premium_since", perfil["premium_since"].clone());
        self.poe_se(
            "premium_guild_since",
            sabido(&perfil["premium_guild_since"]),
        );
        self.poe_se("legacy_username", cheio(perfil, "legacy_username"));
        self.poe_se("bio", cheio(&perfil["user_profile"], "bio"));
        self.poe_se("pronouns", cheio(&perfil["user_profile"], "pronouns"));
        if let Some(hash) = cheio(user, "avatar") {
            self.poe("avatar_hd_url", cdn::avatar_hd(uid, hash));
            self.poe("animated_avatar", cdn::animado(hash));
            self.poe("custom_avatar", true);
        }
        if let Some(hash) = cheio(user, "banner") {
            self.poe("banner_url", cdn::banner(uid, hash));
            self.poe("banner_hd_url", cdn::banner_hd(uid, hash));
            self.poe("has_banner", true);
        }
        self.poe_se("guild_tag", tag(user));
        self.poe_se("accent_color", sabido(&user["accent_color"]));
        self.poe_se("global_name", cheio(user, "global_name"));
    }

    fn membro(&mut self, perfil: &Value, gid: &str) {
        let user = &perfil["user"];
        let membro = perfil.get("guild_member");
        let nick = membro.and_then(|membro| cheio(membro, "nick"));
        self.poe_se("nick", nick);
        if let Some(membro) = membro {
            self.poe_se("joined_at", membro["joined_at"].as_str());
            self.poe_se("boosting_since", membro["premium_since"].as_str());
            if let Some(cargos) = membro["roles"].as_array() {
                self.poe("role_count", cargos.len());
                self.poe("roles", cargos.clone());
            }
            let avatar = cheio(membro, "avatar");
            self.poe_se(
                "avatar_url",
                avatar.map(|hash| cdn::local(gid, txt(user, "id"), hash)),
            );
        } else {
            self.poe_se("boosting_since", perfil["premium_guild_since"].as_str());
        }
        let nome = nick
            .or(cheio(user, "global_name"))
            .or(cheio(user, "username"));
        self.poe_se("display_name", nome);
    }

    fn conexoes(&mut self, perfil: &Value) {
        let Some(contas) = perfil["connected_accounts"].as_array() else {
            return;
        };
        let itens: Vec<Value> = contas
            .iter()
            .filter_map(|c| {
                let tipo = c["type"].as_str()?;
                Some(json!({ "type": tipo, "name": c["name"].as_str().unwrap_or(tipo) }))
            })
            .take(maxconn)
            .collect();
        self.poe("connections", itens);
    }
}

fn sabido(v: &Value) -> Option<Value> {
    Some(v).filter(|v| !v.is_null()).cloned()
}

fn boost(perfil: &Value) -> Option<&str> {
    let seu = perfil["premium_guild_since"].as_str();
    seu.or_else(|| perfil["guild_member"]["premium_since"].as_str())
        .filter(|desde| !desde.is_empty())
}

fn visiveis(perfil: &Value) -> Vec<badge> {
    let user = &perfil["user"];
    let itens: Vec<&Value> = ["badges", "guild_badges"]
        .iter()
        .filter_map(|chave| perfil[chave].as_array())
        .flatten()
        .collect();
    let mut badges = if itens.is_empty() && privado(perfil) {
        badges::das_flags(
            user["public_flags"].as_u64().unwrap_or(0),
            user["bot"] == true,
        )
    } else {
        badges::do_perfil(&itens)
    };
    if let Some(desde) = boost(perfil) {
        if privado(perfil) && !badges.iter().any(badge::eh_boost) {
            badges.push(badge::boost(ms(desde), agora()));
        }
    }
    badges
}

fn deduz(perfil: &Value) -> Vec<badge> {
    let user = &perfil["user"];
    let agora = agora();
    let flags = ["public_flags", "flags"]
        .iter()
        .fold(0, |flags, chave| flags | user[chave].as_u64().unwrap_or(0));
    let mut badges = badges::das_flags(flags, user["bot"] == true);

    let tipo = perfil["premium_type"]
        .as_u64()
        .or_else(|| user["premium_type"].as_u64())
        .unwrap_or(0);
    let nitro = cheio(user, "avatar").is_some_and(cdn::animado) || cheio(user, "banner").is_some();
    if let Some(desde) = cheio(perfil, "premium_since") {
        badges.extend(ms(desde).map(|d| badge::nitro(d, agora)));
        badges.push(badge::oculta("premium", "Assinante Nitro"));
    } else if tipo > 0 || nitro {
        badges.push(badge::oculta("premium", "Nitro detectado no perfil"));
    }
    if let Some(desde) = boost(perfil) {
        badges.push(badge::boost(ms(desde), agora));
    }
    if let Some(nome) = cheio(perfil, "legacy_username") {
        badges.push(badge::oculta(
            "legacy_username",
            format!("Originalmente conhecido como {nome}"),
        ));
    }
    badges
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn perfil_privado() {
        let perfil = |badges: Value, fechado: bool| {
            json!({
                "user": { "id": "1", "username": "ana", "public_flags": 64 },
                "badges": badges,
                "private": fechado,
                "premium_since": null,
                "guild_member": { "premium_since": "2025-02-03T04:05:06.000000+00:00" }
            })
        };
        let ids = |campos: &Value| -> Vec<String> {
            let badges = campos["visible_badges"].as_array().unwrap();
            badges.iter().map(|b| txt(b, "id").to_string()).collect()
        };
        for p in [
            perfil(Value::Null, false),
            perfil(Value::Null, true),
            perfil(json!([]), true),
        ] {
            let campos = campos(&p, "1");
            assert_eq!(campos["private_profile"], true);
            let ids = ids(&campos);
            assert!(ids[0] == "hypesquad_house_1" && ids[1].starts_with("guild_booster"));
        }
        let aberto = campos(&perfil(json!([]), false), "1");
        assert!(aberto["private_profile"] == false && ids(&aberto).is_empty());
        assert!(txt(&aberto["all_badges"][1], "id").starts_with("guild_booster"));
    }
}
