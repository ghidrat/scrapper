use super::badges::{self, badge};
use super::{cdn, cheio, criado, junta, textos, txt};
use crate::tempo::{agora, ms};
use serde_json::{json, Value};

pub fn tag(user: &Value) -> Option<&str> {
    ["primary_guild", "clan"]
        .into_iter()
        .map(|chave| &user[chave])
        .filter(|guild| guild["identity_enabled"] != false)
        .filter_map(|guild| guild["tag"].as_str().map(str::trim))
        .find(|tag| !tag.is_empty())
}

pub fn membro(membro: &Value, gid: &str, dono: Option<&str>) -> Option<Value> {
    let user = &membro["user"];
    let id = cheio(user, "id")?;
    let nome = txt(user, "username");
    let global = cheio(user, "global_name");
    let nick = cheio(membro, "nick");
    let avatar = cheio(user, "avatar");
    let banner = cheio(user, "banner");
    let foto = cheio(membro, "avatar");
    let capa = cheio(membro, "banner");
    let animado = |hash: Option<&str>| hash.is_some_and(cdn::animado);
    let bot = user["bot"] == true;
    let publicas = user["public_flags"].as_u64().unwrap_or(0);
    let flags = publicas | user["flags"].as_u64().unwrap_or(0);
    let boost = membro["premium_since"].as_str();
    let cargos = textos(&membro["roles"]);

    let mut visiveis = badges::das_flags(publicas, bot);
    if let Some(desde) = boost {
        visiveis.push(badge::boost(ms(desde), agora()));
    }
    let mut ocultas = badges::das_flags(flags, bot);
    let nitro = animado(avatar) || banner.is_some() || foto.is_some() || capa.is_some();
    if nitro || user["premium_type"].as_u64().unwrap_or(0) > 0 {
        ocultas.push(badge::oculta(
            "premium",
            "Nitro detectado por avatar/banner animado ou personalizado",
        ));
    }

    let mut pronto = json!({
        "id": id,
        "username": nome,
        "global_name": global,
        "nick": nick,
        "display_name": nick.or(global).unwrap_or(nome),
        "avatar_url": cdn::rosto(user, membro, gid),
        "avatar_hd_url": avatar.map(|hash| cdn::avatar_hd(id, hash)),
        "banner_url": banner.map(|hash| cdn::banner(id, hash)),
        "banner_hd_url": banner.map(|hash| cdn::banner_hd(id, hash)),
        "animated_avatar": animado(avatar) || animado(foto),
        "custom_avatar": avatar.is_some() || foto.is_some(),
        "has_banner": banner.is_some() || capa.is_some(),
        "guild_tag": tag(user),
        "accent_color": user["accent_color"],
        "bot": bot,
        "system": user["system"] == true,
        "discriminator": user["discriminator"].as_str().unwrap_or("0"),
        "public_flags": publicas,
        "joined_at": membro["joined_at"].as_str(),
        "boosting_since": boost,
        "premium_since": null,
        "premium_guild_since": null,
        "bio": null,
        "pronouns": null,
        "legacy_username": null,
        "connections": [],
        "roles": cargos,
        "role_count": cargos.len(),
        "is_owner": dono == Some(id),
        "pending": membro["pending"] == true,
        "created_at": criado(id),
        "enriched": false,
        "private_profile": false,
    });
    junta(&mut pronto, &badges::campos(visiveis, ocultas));
    Some(pronto)
}

pub fn conta(user: &Value, perfil: Option<&Value>) -> Value {
    let perfil = perfil.unwrap_or(&Value::Null);
    let id = txt(user, "id");
    let nome = txt(user, "username");
    let global = cheio(user, "global_name");
    let flags = user["public_flags"].as_u64().unwrap_or(0);
    let bot = user["bot"] == true;

    let itens: Vec<&Value> = perfil["badges"].as_array().into_iter().flatten().collect();
    let mut badges = badges::do_perfil(&itens);
    if badges.is_empty() {
        badges = badges::das_flags(flags, bot);
    }

    json!({
        "id": id,
        "username": nome,
        "global_name": global,
        "display_name": global.unwrap_or(nome),
        "discriminator": user["discriminator"].as_str().unwrap_or("0"),
        "avatar_url": cdn::foto(user),
        "banner_url": cheio(user, "banner").map(|hash| cdn::banner(id, hash)),
        "has_badges": !badges.is_empty(),
        "badges": badges,
        "public_flags": flags,
        "premium_since": perfil["premium_since"],
        "legacy_username": perfil["legacy_username"],
        "bio": perfil["user_profile"]["bio"],
        "created_at": criado(id),
        "bot": bot,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn flags() {
        let m = json!({
            "user": {
                "id": "503511102246789125",
                "username": "a",
                "global_name": "A",
                "public_flags": (1 << 0) | (1 << 9),
                "discriminator": "0"
            },
            "nick": null,
            "roles": ["1", "2"],
            "joined_at": "2024-03-12T18:22:10.000000+00:00"
        });
        let m = membro(&m, "1", None).unwrap();
        assert_eq!(m["display_name"], "A");
        assert_eq!(m["badges"].as_array().unwrap().len(), 2);
        assert_eq!(m["role_count"], 2);
        assert!(txt(&m, "avatar_url").contains("/embed/avatars/"));
    }

    #[test]
    fn tag_e_midia() {
        let m = json!({
            "user": {
                "id": "123456789012345678",
                "username": "og",
                "avatar": "a_deadbeef",
                "banner": "cafebabe",
                "public_flags": 0,
                "primary_guild": { "tag": "DEV", "identity_enabled": true }
            },
            "roles": []
        });
        let m = membro(&m, "1", None).unwrap();
        assert_eq!(m["guild_tag"], "DEV");
        assert_eq!(m["animated_avatar"], true);
        assert_eq!(m["custom_avatar"], true);
        assert_eq!(m["has_banner"], true);
        assert!(txt(&m, "avatar_hd_url").contains("size=4096"));
        assert!(txt(&m, "banner_hd_url").contains("size=4096"));

        let sem = json!({ "primary_guild": { "tag": "NOPE", "identity_enabled": false } });
        assert_eq!(tag(&sem), None);
    }
}
