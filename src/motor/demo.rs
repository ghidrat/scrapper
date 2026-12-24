use super::motor;
use crate::coleta::{evento, eventos};
use crate::discord::badges::{self, badge};
use crate::discord::guild::resumo;
use crate::discord::membro::conta;
use crate::discord::{flake, junta, txt};
use crate::gate::sinal;
use crate::tempo::{agora, dia, iso};
use serde_json::{json, Value};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const espera: Duration = Duration::from_millis(12);

impl motor {
    pub(super) fn entra_demo(&mut self) {
        self.demo = true;
        let conta = conta(&eu(), None);
        self.conta = Some(conta.clone());
        self.guilds = guilds();
        self.publica();
        self.manda(
            json!({ "type": "entrou", "conta": conta, "guilds": self.guilds, "demo": true }),
        );
    }

    pub(super) fn scan_demo(&mut self, alvos: Vec<usize>, parou: &sinal) {
        let gid = self.lista.id.clone();
        let total = alvos.len();
        self.manda(json!({ "type": "scan", "gid": gid, "total": total, "lidos": 0 }));
        let inicio = Instant::now();
        let mut ultimo = inicio;
        let mut feitos = 0;
        for i in alvos {
            if parou() {
                break;
            }
            thread::sleep(espera);
            let membro = &self.lista.membros[i];
            let (uid, campos) = (txt(membro, "id").to_string(), perfil(membro));
            self.lista.poe_perfil(&uid, &campos);
            feitos += 1;
            if ultimo.elapsed() >= self.lista.intervalo() || feitos == total {
                ultimo = Instant::now();
                self.envia();
                let resta =
                    inicio.elapsed().as_secs_f64() / feitos as f64 * (total - feitos) as f64;
                self.manda(json!({
                    "type": "anda",
                    "gid": gid,
                    "feitos": feitos,
                    "total": total,
                    "resta": resta.ceil() as u64,
                }));
            }
        }
        self.envia();
        self.manda(json!({
            "type": "scanfim", "gid": gid, "feitos": feitos, "total": total, "parou": parou()
        }));
    }
}

pub fn le_demo(gids: Vec<String>) -> eventos {
    let (envia, recebe) = mpsc::channel();
    for (i, gid) in gids.iter().enumerate() {
        let membros = membros(gid);
        let total = membros.len();
        let _ = envia.send((i, evento::membros(membros)));
        let _ = envia.send((i, evento::fim { via: "demo", total }));
    }
    recebe
}

const nomes: [&str; 20] = [
    "Lucas",
    "Marina",
    "Rafael",
    "Bianca",
    "Thiago",
    "Camila",
    "Gustavo",
    "Letícia",
    "Bruno",
    "Sofia",
    "Diego",
    "Helena",
    "Vinícius",
    "Larissa",
    "Pedro",
    "Isabela",
    "André",
    "Júlia",
    "Felipe",
    "Manuela",
];
const familias: [&str; 14] = [
    "Almeida", "Souza", "Costa", "Oliveira", "Santos", "Pereira", "Lima", "Ferreira", "Rocha",
    "Martins", "Barbosa", "Ribeiro", "Cardoso", "Moraes",
];
const curtos: [&str; 8] = ["xy", "kai", "zen", "k9x", "rv", "leo", "nx7", "sol"];
const tags: [&str; 5] = ["DEV", "BR", "VIP", "RUST", "OG"];

const gente: [u64; 12] = [
    1 << 0 | 1 << 18 | 1 << 9,
    1 << 1 | 1 << 14,
    1 << 2 | 1 << 6,
    1 << 7,
    1 << 8,
    1 << 3,
    1 << 14,
    1 << 17,
    1 << 22,
    1 << 9,
    1 << 22 | 1 << 3,
    1 << 18,
];
const robo: u64 = 1 << 16 | 1 << 19;

const origem: i64 = 1_438_000_000_000;
const periodo: u64 = 3_400;
const chegada: i64 = 1_690_000_000_000;
const passo: i64 = 864_000;
const boosts: [i64; 3] = [105, 400, 760];
const nitromax: i64 = 1_220;
const nitromin: i64 = 760;

fn eu() -> Value {
    json!({
        "id": "503511102246789125",
        "username": "voce",
        "global_name": "Você",
        "discriminator": "0",
        "avatar": null,
        "public_flags": 1 << 9 | 1 << 22,
    })
}

fn guilds() -> Vec<Value> {
    let guild = |id: &str, nome: &str, membros: u64, online: u64| {
        resumo(&json!({
            "id": id,
            "name": nome,
            "owner": nome == "Nebula Hub",
            "permissions": "0",
            "approximate_member_count": membros,
            "approximate_presence_count": online,
        }))
    };
    vec![
        guild("1185046201831166063", "Nebula Hub", 1_482, 391),
        guild("1052851624068374560", "Clube de Testes", 48_620, 12_240),
        guild("1098765432101234567", "Oficina de Bots", 101_234, 18_221),
        guild("1140957094226231316", "Valorant Brasil", 7_420, 2_280),
        guild("982341126206837760", "Design & Café", 312, 64),
        guild(
            "1214546201831168191",
            "Minecraft BR — Servidor Oficial",
            9_985,
            1_402,
        ),
        guild("1320046201831166991", "Rust Brasil", 1_960, 412),
    ]
}

fn membros(gid: &str) -> Vec<Value> {
    let digitos = gid.chars().filter_map(|c| c.to_digit(10));
    let semente = digitos.fold(17_u64, |semente, d| {
        semente.wrapping_mul(31).wrapping_add(u64::from(d) + 1)
    });
    let qtd = if gid.ends_with(['0', '3']) { 68 } else { 54 };
    (0..qtd).map(|n| pessoa { n, semente }.monta()).collect()
}

pub fn perfil(membro: &Value) -> Value {
    let id = txt(membro, "id");
    let n: u64 = id.parse().unwrap_or(0);
    let agora = agora();
    let mut campos = json!({ "id": id, "enriched": true, "private_profile": false });
    let mut visiveis: Vec<badge> =
        serde_json::from_value(membro["visible_badges"].clone()).unwrap_or_default();
    let mut ocultas = Vec::new();

    let boost = visiveis.iter().any(badge::eh_boost);
    let nitro = if n.is_multiple_of(3) || (boost && !n.is_multiple_of(5)) {
        Some(nitromax)
    } else {
        n.is_multiple_of(4).then_some(nitromin)
    };
    if let Some(dias) = nitro {
        let desde = agora - dias * dia;
        visiveis.push(badge::nitro(desde, agora));
        campos["premium_since"] = json!(iso(desde));
    }
    if n % 5 == 1 {
        ocultas.push(badge::oculta(
            "hypesquad_house_2",
            "Ocultada nas configurações de perfil",
        ));
    }
    if n.is_multiple_of(7) {
        let antigo = format!(
            "Originalmente conhecido como antigo#{:04}",
            n % 9_000 + 1_000
        );
        let b = badge::oculta("legacy_username", antigo);
        if n.is_multiple_of(2) {
            ocultas.push(b);
        } else {
            visiveis.push(badge { hidden: false, ..b });
        }
    }
    if n.is_multiple_of(5) {
        campos["bio"] = json!("Entusiasta de comunidades, design e código aberto. ✦");
        campos["connections"] = match n % 3 {
            0 => {
                json!([{ "type": "github", "name": "dev" }, { "type": "spotify", "name": "Playlist" }])
            }
            1 => {
                json!([{ "type": "steam", "name": "player" }, { "type": "twitter", "name": "@handle" }])
            }
            _ => {
                json!([{ "type": "twitch", "name": "live" }, { "type": "youtube", "name": "Channel" }])
            }
        };
    }
    junta(&mut campos, &badges::campos(visiveis, ocultas));
    campos
}

struct pessoa {
    n: u64,
    semente: u64,
}

impl pessoa {
    fn monta(&self) -> Value {
        let bot = self.n % 13 == 12;
        let boost = self.n % 4 == 2 || matches!(self.n, 1 | 2);
        let apelido = self.n % 4 == 1 && self.curto().is_none();
        let (nome, familia) = self.nome();
        let tag =
            json!({ "tag": self.escolhe(&tags, self.n + self.semente), "identity_enabled": true });
        let entrou = chegada + self.n as i64 * passo + (self.semente % 97) as i64 * 31_000;
        let desde = agora() - boosts[self.n as usize % boosts.len()] * dia;
        json!({
            "user": {
                "id": self.id(),
                "username": if bot { format!("{}bot", nome.to_lowercase()) } else { self.user() },
                "global_name": if bot {
                    format!("{nome} App")
                } else {
                    self.curto().map_or_else(|| format!("{nome} {familia}"), String::from)
                },
                "discriminator": if self.n % 9 == 3 { "1337" } else { "0" },
                "avatar": null,
                "public_flags": if bot { robo } else { self.flags() },
                "bot": bot,
                "primary_guild": self.n.is_multiple_of(4).then_some(tag),
            },
            "nick": apelido.then(|| format!("{nome} ✦")),
            "roles": [],
            "joined_at": iso(entrou),
            "pending": false,
            "premium_since": boost.then(|| iso(desde)),
        })
    }

    fn id(&self) -> String {
        let dias = (self.n * 365 + self.semente % 7 * 90) % periodo;
        let criada = origem + dias as i64 * dia;
        let seq = self.n.wrapping_mul(2_654_435_761) ^ self.semente.wrapping_mul(40_503);
        flake(criada as u64, seq & 0xfff).to_string()
    }

    fn nome(&self) -> (&'static str, &'static str) {
        (
            self.escolhe(&nomes, self.n * 7 + self.semente),
            self.escolhe(&familias, self.n * 11 + self.semente / 3),
        )
    }

    fn curto(&self) -> Option<&'static str> {
        curtos.get(self.n as usize).copied()
    }

    fn user(&self) -> String {
        if let Some(curto) = self.curto() {
            return curto.to_string();
        }
        let (nome, familia) = self.nome();
        let limpo: String = format!("{nome}.{familia}")
            .to_lowercase()
            .chars()
            .map(|c| {
                if c.is_ascii_alphabetic() || c == '.' {
                    c
                } else {
                    'a'
                }
            })
            .collect();
        format!("{limpo}{:02}", (self.n * 3 + self.semente) % 97)
    }

    fn flags(&self) -> u64 {
        if self.n.is_multiple_of(3) {
            0
        } else if self.n % 5 == 1 {
            self.escolhe(&gente, self.n + self.semente)
        } else {
            self.escolhe(&gente, self.n * 5 + 2)
        }
    }

    fn escolhe<T: Copy>(&self, opcoes: &[T], n: u64) -> T {
        opcoes[(n % opcoes.len() as u64) as usize]
    }
}
