use super::cheio;
use super::nomes;
use crate::tempo::dia;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

const mes: f64 = 30.4375;
const comandos: u32 = 19;

const porflag: [(u32, &str); 12] = [
    (0, "staff"),
    (1, "partner"),
    (2, "hypesquad"),
    (3, "bug_hunter_level_1"),
    (6, "hypesquad_house_1"),
    (7, "hypesquad_house_2"),
    (8, "hypesquad_house_3"),
    (9, "early_supporter"),
    (14, "bug_hunter_level_2"),
    (17, "verified_developer"),
    (18, "certified_moderator"),
    (22, "active_developer"),
];

const nitros: [(u32, &str); 9] = [
    (72, "premium_tenure_72_month_v2"),
    (60, "premium_tenure_60_month_v2"),
    (36, "premium_tenure_36_month_v2"),
    (24, "premium_tenure_24_month_v2"),
    (12, "premium_tenure_12_month_v2"),
    (6, "premium_tenure_6_month_v2"),
    (3, "premium_tenure_3_month_v2"),
    (1, "premium_tenure_1_month_v2"),
    (0, "premium"),
];

const boosts: [(u32, &str); 9] = [
    (24, "guild_booster_lvl9"),
    (18, "guild_booster_lvl8"),
    (15, "guild_booster_lvl7"),
    (12, "guild_booster_lvl6"),
    (9, "guild_booster_lvl5"),
    (6, "guild_booster_lvl4"),
    (3, "guild_booster_lvl3"),
    (2, "guild_booster_lvl2"),
    (0, "guild_booster_lvl1"),
];

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct badge {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl badge {
    fn nova(id: &str) -> Self {
        Self {
            id: id.to_string(),
            name: nome(id),
            desc: None,
            icon: None,
            hidden: false,
        }
    }

    pub fn oculta(id: &str, desc: impl Into<String>) -> Self {
        Self {
            desc: Some(desc.into()),
            hidden: true,
            ..Self::nova(id)
        }
    }

    pub fn nitro(desde: i64, agora: i64) -> Self {
        let meses = meses(desde, agora);
        let desc = ha("Assinante Nitro", meses).unwrap_or_else(|| "Assinante Nitro".to_string());
        Self {
            desc: Some(desc),
            ..Self::nova(nivel(&nitros, meses))
        }
    }

    pub fn boost(desde: Option<i64>, agora: i64) -> Self {
        let meses = desde.map_or(0, |desde| meses(desde, agora));
        let desc = ha("Impulsionando", meses).unwrap_or_else(|| "Server Booster".to_string());
        Self {
            desc: Some(desc),
            ..Self::nova(nivel(&boosts, meses))
        }
    }

    pub fn eh_boost(&self) -> bool {
        self.id.starts_with("guild_booster")
    }

    fn eh_nitro(&self) -> bool {
        self.id.starts_with("premium_tenure")
    }
}

pub fn das_flags(flags: u64, bot: bool) -> Vec<badge> {
    let tem = |bit: u32| flags & (1 << bit) != 0;
    let mut badges: Vec<badge> = porflag
        .iter()
        .filter(|(bit, _)| tem(*bit))
        .map(|(_, id)| badge::nova(id))
        .collect();
    if bot && tem(comandos) {
        badges.push(badge::nova("bot_commands"));
    }
    ordena(&mut badges);
    badges
}

pub fn do_perfil(itens: &[&Value]) -> Vec<badge> {
    let limpo = |item: &Value, chave: &str| {
        cheio(item, chave)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let mut badges: Vec<badge> = itens
        .iter()
        .filter_map(|item| {
            let id = item["id"].as_str()?;
            Some(badge {
                desc: limpo(item, "description"),
                icon: limpo(item, "icon"),
                ..badge::nova(id)
            })
        })
        .collect();
    ordena(&mut badges);
    badges
}

pub fn campos(mut visiveis: Vec<badge>, ocultas: Vec<badge>) -> Value {
    ordena(&mut visiveis);
    let todas = todas(&visiveis, ocultas);
    json!({
        "badges": visiveis,
        "visible_badges": visiveis,
        "all_badges": todas,
        "has_badges": !visiveis.is_empty(),
        "has_any_badges": !todas.is_empty(),
        "hidden_badge_count": todas.iter().filter(|badge| badge.hidden).count(),
    })
}

fn ordena(badges: &mut Vec<badge>) {
    badges.sort_by(|a, b| (ordem(&a.id), &a.id, a.hidden).cmp(&(ordem(&b.id), &b.id, b.hidden)));
    badges.dedup_by(|a, b| a.id == b.id);
}

fn todas(visiveis: &[badge], ocultas: Vec<badge>) -> Vec<badge> {
    let vistas: HashSet<&str> = visiveis.iter().map(|badge| badge.id.as_str()).collect();
    let nitro = visiveis.iter().any(badge::eh_nitro);
    let boost = visiveis.iter().any(badge::eh_boost);
    let tem = |badge: &badge| {
        vistas.contains(badge.id.as_str())
            || (nitro && (badge.id == "premium" || badge.eh_nitro()))
            || (boost && badge.eh_boost())
    };
    let mut todas: Vec<badge> = visiveis
        .iter()
        .map(|badge| badge {
            hidden: false,
            ..badge.clone()
        })
        .collect();
    todas.extend(
        ocultas
            .into_iter()
            .filter(|badge| !tem(badge))
            .map(|badge| badge {
                hidden: true,
                ..badge
            }),
    );
    ordena(&mut todas);
    todas
}

fn ordem(id: &str) -> u8 {
    match id {
        "staff" => 0,
        "partner" => 1,
        "certified_moderator" => 2,
        "hypesquad" => 3,
        "bug_hunter_level_2" => 5,
        "bug_hunter_level_1" => 6,
        "active_developer" => 7,
        "verified_developer" => 8,
        "early_supporter" => 9,
        "premium" | "nitro_starter" => 10,
        "legacy_username" => 12,
        "bot_commands" | "automod" => 13,
        "quest_completed" | "orb_profile_badge" => 14,
        _ if id.starts_with("hypesquad_house") => 4,
        _ if id.starts_with("premium_tenure") => 10,
        _ if id.starts_with("guild_booster") => 11,
        _ => 20,
    }
}

fn nome(id: &str) -> String {
    match nomes::nome(id) {
        Some(nome) => nome.to_string(),
        None => id.split('_').map(palavra).collect::<Vec<_>>().join(" "),
    }
}

fn palavra(p: &str) -> String {
    if let Some(n) = p.strip_prefix("lvl") {
        return format!("Nível {n}");
    }
    let mut letras = p.chars();
    letras.next().map_or_else(String::new, |c| {
        c.to_uppercase().collect::<String>() + letras.as_str()
    })
}

fn meses(desde: i64, agora: i64) -> u32 {
    ((agora - desde).max(0) as f64 / dia as f64 / mes) as u32
}

fn ha(que: &str, meses: u32) -> Option<String> {
    match meses {
        0 => None,
        1 => Some(format!("{que} há 1 mês")),
        _ => Some(format!("{que} há {meses} meses")),
    }
}

fn nivel(niveis: &[(u32, &'static str)], meses: u32) -> &'static str {
    let i = niveis.iter().position(|(min, _)| meses >= *min);
    niveis[i.unwrap_or(niveis.len() - 1)].1
}

#[cfg(test)]
mod testes {
    use super::*;

    const agora: i64 = 2_000_000_000_000;

    #[test]
    fn flags() {
        let flags = (1 << 0) | (1 << 6) | (1 << 9) | (1 << 22);
        let ids: Vec<String> = das_flags(flags, false)
            .into_iter()
            .map(|badge| badge.id)
            .collect();
        assert_eq!(
            ids,
            [
                "staff",
                "hypesquad_house_1",
                "active_developer",
                "early_supporter"
            ]
        );
    }

    #[test]
    fn nomes_novos() {
        assert_eq!(nome("staff"), "Discord Staff");
        assert_eq!(nome("guild_booster_lvl5"), "Server Booster (9 meses)");
        assert_eq!(nome("unknown_badge"), "Unknown Badge");
        assert_eq!(nome("new_badge_lvl2"), "New Badge Nível 2");
    }

    #[test]
    fn niveis_nitro() {
        let id = |dias: i64| badge::nitro(agora - dias * dia, agora).id;
        assert_eq!(id(10), "premium");
        assert_eq!(id(40), "premium_tenure_1_month_v2");
        assert_eq!(id(100), "premium_tenure_3_month_v2");
        assert_eq!(id(1120), "premium_tenure_36_month_v2");
        assert_eq!(id(1850), "premium_tenure_60_month_v2");
        assert_eq!(id(2250), "premium_tenure_72_month_v2");
    }

    #[test]
    fn niveis_boost() {
        let id = |dias: i64| badge::boost(Some(agora - dias * dia), agora).id;
        assert_eq!(badge::boost(None, agora).id, "guild_booster_lvl1");
        assert_eq!(id(10), "guild_booster_lvl1");
        assert_eq!(id(95), "guild_booster_lvl3");
        assert_eq!(id(750), "guild_booster_lvl9");
    }

    #[test]
    fn ocultas_entram() {
        let ocultas = |ids: &[&str]| {
            ids.iter()
                .map(|id| badge::oculta(id, ""))
                .collect::<Vec<_>>()
        };
        let visiveis = [badge::nova("premium"), badge::nova("staff")];
        let todas = todas(
            &visiveis,
            ocultas(&["staff", "premium_tenure_36_month_v2", "hypesquad_house_1"]),
        );
        let oculta = |id: &str| todas.iter().find(|badge| badge.id == id).unwrap().hidden;
        assert!(!oculta("staff"));
        assert!(oculta("premium_tenure_36_month_v2"));
        assert!(oculta("hypesquad_house_1"));
    }

    #[test]
    fn visivel_vence() {
        let visiveis = [
            badge::nova("premium_tenure_36_month_v2"),
            badge::nova("guild_booster_lvl6"),
        ];
        let ocultas = [
            "premium",
            "premium_tenure_24_month_v2",
            "guild_booster_lvl3",
        ]
        .map(|id| badge::oculta(id, ""));
        assert_eq!(todas(&visiveis, ocultas.to_vec()).len(), 2);
    }
}
