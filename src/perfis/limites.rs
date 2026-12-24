use super::ritmo::ritmo;
use crate::disco::{pasta, troca};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub fn carrega(conta: &str) -> Option<ritmo> {
    todos(&arquivo()).remove(conta)
}

pub fn salva(conta: &str, ritmo: &ritmo) {
    grava(&arquivo(), conta, ritmo);
}

fn arquivo() -> PathBuf {
    pasta().join("scrapper_limits.json")
}

fn todos(arq: &Path) -> HashMap<String, ritmo> {
    fs::read(arq)
        .ok()
        .and_then(|json| serde_json::from_slice(&json).ok())
        .unwrap_or_default()
}

fn grava(arq: &Path, conta: &str, ritmo: &ritmo) {
    let mut ritmos = todos(arq);
    ritmos.insert(conta.to_string(), ritmo.clone());
    let _ = troca(arq, |saida| Ok(serde_json::to_writer(saida, &ritmos)?));
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::discord::rest::resp;
    use crate::perfis::modo;
    use crate::perfis::ritmo::{quem, vez};
    use crate::tempo::agora;
    use std::time::Duration;

    #[test]
    fn por_conta() {
        let arq = std::env::temp_dir().join(format!("scrapper-limits-{}.json", std::process::id()));
        let _ = fs::remove_file(&arq);
        assert!(todos(&arq).is_empty());

        let mut pausado = ritmo::default();
        pausado.entra(agora(), quem::pessoa, modo::padrao);
        pausado.sai(
            agora(),
            &resp {
                status: 429,
                json: None,
                pausa: Some(Duration::from_secs(3_600)),
            },
        );
        grava(&arq, "1", &pausado);
        grava(&arq, "2", &ritmo::default());

        let mut ritmos = todos(&arq);
        let mut entra = |id: &str| {
            ritmos
                .get_mut(id)
                .unwrap()
                .entra(agora(), quem::pessoa, modo::padrao)
        };
        assert!(matches!(entra("1"), vez::espera(_)));
        assert_eq!(entra("2"), vez::vai);

        fs::write(&arq, "{ torto").unwrap();
        assert!(todos(&arq).is_empty());
        let _ = fs::remove_file(&arq);
    }
}
