use crate::perfis::modo;
use serde_json::{json, Value};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};

const semnome: &str = "scrapper_export.txt";

pub fn pasta() -> PathBuf {
    let exe = env::current_exe().unwrap_or_default();
    exe.parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

pub fn exports() -> PathBuf {
    pasta().join("exports")
}

pub fn troca(
    arq: &Path,
    grava: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>,
) -> io::Result<()> {
    let tmp = arq.with_extension("json.tmp");
    let mut saida = BufWriter::new(File::create(&tmp)?);
    grava(&mut saida)?;
    saida.into_inner()?;
    fs::rename(&tmp, arq)
}

pub fn prefs() -> Value {
    let salvas = fs::read(arquivo())
        .ok()
        .and_then(|json| serde_json::from_slice::<Value>(&json).ok());
    let mut prefs = salvas.filter(Value::is_object).unwrap_or_else(|| json!({}));
    prefs["speed"] = json!(modo::le(&prefs).nome());
    if !prefs["badgeMode"].is_string() {
        prefs["badgeMode"] = json!("visible");
    }
    if !prefs["presets"].is_array() {
        prefs["presets"] = json!([]);
    }
    prefs
}

pub fn salva(prefs: &Value) {
    let _ = troca(&arquivo(), |saida| {
        Ok(serde_json::to_writer_pretty(saida, prefs)?)
    });
}

pub fn exporta(nome: &str, texto: &str) -> Result<String, String> {
    let pasta = exports();
    let nome = limpo(nome);
    fs::create_dir_all(&pasta).map_err(|e| format!("Falha ao criar pasta exports: {e}"))?;
    fs::write(pasta.join(&nome), texto).map_err(|e| format!("Falha ao gravar arquivo: {e}"))?;
    Ok(nome)
}

fn arquivo() -> PathBuf {
    pasta().join("scrapper_state.json")
}

fn limpo(nome: &str) -> String {
    let nome: String = nome
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .collect();
    match nome.trim_matches('.') {
        "" => semnome.to_string(),
        nome => nome.to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nao_sai_da_pasta() {
        assert_eq!(limpo("../../evil.txt"), "evil.txt");
        assert_eq!(limpo("guild_123-export.csv"), "guild_123-export.csv");
        assert_eq!(limpo("///"), semnome);
    }
}
