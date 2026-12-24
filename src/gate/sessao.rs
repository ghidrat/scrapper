use super::canais::{acesso, canal};
use super::login;
use crate::discord::guild::{bits, bruta};
use crate::discord::{cheio, textos, txt};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Default)]
pub struct sessao {
    user: Value,
    token: Option<String>,
    lista: Vec<Value>,
    guilds: HashMap<String, guild>,
}

#[derive(Clone, Debug, Default)]
pub struct guild {
    pub dono: Option<String>,
    pub membros: u64,
    pub online: u64,
    pub grupos: usize,
    pub acesso: acesso,
    pub primeiros: Vec<Value>,
}

impl sessao {
    pub fn login(&self) -> login {
        login {
            user: self.user.clone(),
            guilds: self.lista.clone(),
            token: self.token.clone(),
        }
    }

    pub fn uid(&self) -> Option<&str> {
        self.user["id"].as_str()
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub fn guild(&self, id: &str) -> Option<&guild> {
        self.guilds.get(id)
    }

    pub fn comeca(&mut self, pronto: &Value) {
        if let Some(user) = pronto.get("user") {
            self.user = user.clone();
        }
        if let Some(token) = cheio(pronto, "auth_token") {
            self.token = Some(token.to_string());
        }
        let users: HashMap<&str, &Value> = pronto
            .get("user")
            .into_iter()
            .chain(pronto["users"].as_array().into_iter().flatten())
            .filter_map(|user| Some((user["id"].as_str()?, user)))
            .collect();
        for (i, guild) in pronto["guilds"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
        {
            let unidos = pronto["merged_members"][i].as_array();
            self.poe_guild(guild, unidos.map_or(&[], Vec::as_slice), &users);
        }
    }

    pub fn poe_online(&mut self, extra: &Value) {
        let guilds = extra["guilds"].as_array().into_iter().flatten();
        let presentes = extra["merged_presences"]["guilds"]
            .as_array()
            .into_iter()
            .flatten();
        for (guild, presentes) in guilds.zip(presentes) {
            let online = presentes.as_array().map_or(0, Vec::len) as u64;
            if let Some(estado) = self.guilds.get_mut(txt(guild, "id")) {
                estado.online = estado.online.max(online);
            }
        }
    }

    pub fn ordena(&mut self, pronto: &Value) {
        let uid = self.uid().unwrap_or("");
        let mut lista: Vec<Value> = pronto["guilds"]
            .as_array()
            .into_iter()
            .flatten()
            .map(bruta::new)
            .filter_map(|guild| {
                let estado = self.guilds.get(guild.id())?;
                let online = Some(estado.online).filter(|online| *online > 0);
                Some(guild.monta(uid, &estado.acesso.meus, online))
            })
            .collect();
        lista.sort_by_cached_key(|guild| txt(guild, "name").to_lowercase());
        self.lista = lista;
    }

    pub fn poe_guild(&mut self, dados: &Value, juntos: &[Value], users: &HashMap<&str, &Value>) {
        let guild = bruta::new(dados);
        if guild.id().is_empty() {
            return;
        }
        let mut cargos = HashMap::new();
        let mut grupos = 0;
        for cargo in guild.cargos() {
            if let Some(id) = cargo["id"].as_str() {
                cargos.insert(id.to_string(), bits(&cargo["permissions"]));
                grupos += usize::from(cargo["hoist"] == true);
            }
        }
        let membros = || dados["members"].as_array().into_iter().flatten();
        let acesso = acesso {
            canais: dados["channels"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(canal::le)
                .collect(),
            cargos,
            meus: self.meus(membros().chain(juntos)),
        };
        let unidos = juntos.iter().filter_map(|membro| {
            let mut membro = membro.clone();
            if membro.get("user").is_none() {
                let user = *users.get(txt(&membro, "user_id"))?;
                membro
                    .as_object_mut()?
                    .insert("user".to_string(), user.clone());
            }
            Some(membro)
        });
        let antes = self
            .guilds
            .get(guild.id())
            .map_or(0, |antiga| antiga.online);
        let estado = guild {
            dono: guild.dono().map(String::from),
            membros: guild.qtd("member_count").unwrap_or(0),
            online: guild
                .qtd("approximate_presence_count")
                .unwrap_or(0)
                .max(antes),
            grupos,
            acesso,
            primeiros: membros().cloned().chain(unidos).collect(),
        };
        self.guilds.insert(guild.id().to_string(), estado);
    }

    fn meus<'a>(&self, membros: impl Iterator<Item = &'a Value>) -> Vec<String> {
        let uid = self.uid();
        membros
            .filter(|membro| {
                let id = membro["user"]["id"]
                    .as_str()
                    .or_else(|| membro["user_id"].as_str());
                id.is_some() && id == uid
            })
            .map(|membro| textos(&membro["roles"]))
            .find(|cargos| !cargos.is_empty())
            .unwrap_or_default()
            .into_iter()
            .map(String::from)
            .collect()
    }
}
