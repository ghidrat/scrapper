pub mod badges;
mod cdn;
pub mod guild;
pub mod membro;
mod nomes;
pub mod op;
pub mod perfil;
pub mod props;
pub mod rest;

use serde_json::Value;

const inicio: u64 = 1_420_070_400_000;
const desvio: u32 = 22;

pub fn txt<'a>(obj: &'a Value, chave: &str) -> &'a str {
    obj[chave].as_str().unwrap_or("")
}

pub fn cheio<'a>(obj: &'a Value, chave: &str) -> Option<&'a str> {
    obj[chave].as_str().filter(|t| !t.is_empty())
}

pub fn textos(lista: &Value) -> Vec<&str> {
    lista
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

pub fn junta(alvo: &mut Value, campos: &Value) {
    if let (Some(alvo), Some(campos)) = (alvo.as_object_mut(), campos.as_object()) {
        for (chave, v) in campos {
            alvo.insert(chave.clone(), v.clone());
        }
    }
}

pub fn hora(id: &str) -> Option<u64> {
    Some(id.parse::<u64>().ok()? >> desvio)
}

pub fn criado(id: &str) -> Option<i64> {
    Some((hora(id)? + inicio) as i64)
}

pub fn flake(ms: u64, seq: u64) -> u64 {
    ((ms - inicio) << desvio) | seq
}
