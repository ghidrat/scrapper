use super::{cdn, cheio, txt};
use serde_json::{json, Value};

const semnome: &str = "Servidor sem nome";

pub fn resumo(guild: &Value) -> Value {
    let id = txt(guild, "id");
    json!({
        "id": id,
        "name": guild["name"].as_str().unwrap_or(semnome),
        "icon_url": cheio(guild, "icon").map(|hash| cdn::icone(id, hash)),
        "owner": guild["owner"] == true,
        "permissions": guild.get("permissions").unwrap_or(&json!("0")),
        "members": guild["approximate_member_count"],
        "online": guild["approximate_presence_count"],
    })
}

pub struct bruta<'a> {
    dados: &'a Value,
}

impl<'a> bruta<'a> {
    pub fn new(dados: &'a Value) -> Self {
        Self { dados }
    }

    pub fn id(&self) -> &'a str {
        self.dados["id"]
            .as_str()
            .or_else(|| self.dados["properties"]["id"].as_str())
            .unwrap_or("")
    }

    pub fn dono(&self) -> Option<&'a str> {
        self.campo("owner_id")
    }

    pub fn qtd(&self, chave: &str) -> Option<u64> {
        self.dados[chave]
            .as_u64()
            .or_else(|| self.dados["properties"][chave].as_u64())
    }

    pub fn cargos(&self) -> impl Iterator<Item = &'a Value> {
        let cargos = self.dados["roles"]
            .as_array()
            .or_else(|| self.dados["properties"]["roles"].as_array());
        cargos.into_iter().flatten()
    }

    fn campo(&self, chave: &str) -> Option<&'a str> {
        self.dados["properties"][chave]
            .as_str()
            .or_else(|| self.dados[chave].as_str())
    }

    pub fn monta(&self, conta: &str, meus: &[String], online: Option<u64>) -> Value {
        let id = self.id();
        let dono = self.dono().filter(|dono| !dono.is_empty());
        let minha = !conta.is_empty() && dono == Some(conta);
        let tenho = |r: &str| r == id || meus.iter().any(|meu| meu == r);
        let soma = self
            .cargos()
            .filter(|cargo| tenho(txt(cargo, "id")))
            .fold(0, |soma, cargo| soma | bits(&cargo["permissions"]));
        let perms = if minha { admin } else { soma };
        let icone = self.campo("icon").filter(|hash| !hash.is_empty());
        json!({
            "id": id,
            "name": self.campo("name").unwrap_or(semnome),
            "icon_url": icone.map(|hash| cdn::icone(id, hash)),
            "owner": minha,
            "owner_id": dono,
            "permissions": perms.to_string(),
            "members": self.qtd("member_count"),
            "online": online.or_else(|| self.qtd("approximate_presence_count")),
        })
    }
}

const expulsa: u64 = 1 << 1;
const bane: u64 = 1 << 2;
pub const admin: u64 = 1 << 3;
const gere: u64 = 1 << 5;
pub const ver: u64 = 1 << 10;
const nomeia: u64 = 1 << 28;
const modera: u64 = 1 << 40;

pub fn bits(v: &Value) -> u64 {
    match v {
        Value::String(t) => t.parse().unwrap_or(0),
        _ => v.as_u64().unwrap_or(0),
    }
}

pub fn pode_buscar(guild: &Value) -> bool {
    pode(guild, expulsa | bane | gere | modera)
}

pub fn pode_listar(guild: &Value) -> bool {
    pode(guild, expulsa | bane | nomeia)
}

fn pode(guild: &Value, quer: u64) -> bool {
    guild["owner"] == true || bits(&guild["permissions"]) & (quer | admin) != 0
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn com(bit: u32) -> Value {
        json!({ "owner": false, "permissions": (1u64 << bit).to_string() })
    }

    #[test]
    fn quem_busca() {
        assert!(pode_buscar(&json!({ "owner": true, "permissions": "0" })));
        assert!([1, 2, 3, 5, 40]
            .into_iter()
            .all(|bit| pode_buscar(&com(bit))));
        assert!(![10, 11].into_iter().any(|bit| pode_buscar(&com(bit))));
        assert!(!pode_buscar(&json!({ "owner": false, "permissions": "0" })));
    }

    #[test]
    fn quem_lista() {
        assert!(pode_listar(&json!({ "owner": true, "permissions": "0" })));
        assert!([1, 2, 3, 28].into_iter().all(|bit| pode_listar(&com(bit))));
        assert!(![5, 10, 11, 40]
            .into_iter()
            .any(|bit| pode_listar(&com(bit))));
    }
}
