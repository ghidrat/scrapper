use super::motor;
use super::quadro::lista;
use crate::discord::guild::resumo;
use crate::discord::membro::conta;
use crate::discord::props::props;
use crate::discord::txt;
use crate::gate::{gate, gerro};
use crate::sync::trava;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

const prazo: Duration = Duration::from_secs(25);

impl motor {
    pub(super) fn entra(&mut self, colado: &str) {
        let token = le_token(colado);
        if token.valor.is_empty() {
            return self.recusa("Informe o token da conta.");
        }
        self.encerra();
        self.leitor.salva_ritmo();
        if token.valor.eq_ignore_ascii_case("demo") {
            return self.entra_demo();
        }

        self.etapa("props");
        self.props = props::busca();
        let auth = if token.bot {
            format!("Bot {}", token.valor)
        } else {
            token.valor
        };
        self.autentica(auth.clone(), token.bot);

        let mut avisos = Vec::new();
        if !token.bot {
            match self.pelo_gate(auth) {
                Ok(()) => return,
                Err(gerro {
                    codigo: Some(codigo),
                    msg,
                }) => {
                    avisos.push(format!(
                        "Gateway recusou a conexão ({codigo}): {msg}. Usando modo REST."
                    ));
                }
                Err(gerro { codigo: None, msg }) => {
                    avisos.push(format!("Gateway indisponível ({msg}). Usando modo REST."));
                }
            }
        }
        if let Err(msg) = self.pelo_rest(avisos) {
            self.cred = None;
            self.recusa(&msg);
        }
    }

    pub(super) fn sai(&mut self) {
        self.leitor.salva_ritmo();
        self.encerra();
        trava(&self.ctx.sessao).donos.clear();
        self.publica();
        self.manda(json!({ "type": "saiu" }));
    }

    fn encerra(&mut self) {
        self.gate = None;
        self.cred = None;
        self.demo = false;
        self.conta = None;
        self.guilds.clear();
        self.lista = lista::default();
    }

    fn pelo_gate(&mut self, token: String) -> Result<(), gerro> {
        self.etapa("gate");
        let gate = gate::abre(token, self.props.clone());
        let login = gate.login(prazo)?;
        if let Some(token) = login.token {
            self.autentica(token, false);
        }
        let conta = self.abre_conta(&login.user);
        self.guilds = login.guilds;
        self.completa();
        self.gate = Some(gate);
        self.publica();
        self.manda(json!({ "type": "entrou", "conta": conta, "guilds": self.guilds }));
        Ok(())
    }

    fn pelo_rest(&mut self, mut avisos: Vec<String>) -> Result<(), String> {
        self.etapa("conta");
        let user = self.usuario()?;
        let conta = self.abre_conta(&user);

        self.etapa("guilds");
        match self.le_guilds() {
            Ok(guilds) => self.guilds = guilds.iter().map(resumo).collect(),
            Err(aviso) => avisos.push(aviso),
        }
        self.publica();
        let mut ev = json!({ "type": "entrou", "conta": conta, "guilds": self.guilds });
        if !avisos.is_empty() {
            ev["aviso"] = json!(avisos.join(" "));
        }
        self.manda(ev);
        Ok(())
    }

    fn usuario(&self) -> Result<Value, String> {
        let resp = self
            .api
            .pede("GET", "/users/@me", None, &|| false)
            .map_err(|e| format!("Não foi possível conectar à API do Discord. {e}"))?;
        match resp.status {
            200 if resp.corpo()["id"].is_string() => Ok(resp.json.unwrap_or_default()),
            200 => Err("Resposta inesperada da API do Discord.".to_string()),
            401 => Err("Token inválido ou expirado.".to_string()),
            _ => Err(format!("A API recusou o token: {}", resp.msg())),
        }
    }

    fn le_guilds(&self) -> Result<Vec<Value>, String> {
        let resp = self
            .api
            .pede(
                "GET",
                "/users/@me/guilds?limit=200&with_counts=true",
                None,
                &|| false,
            )
            .map_err(|e| format!("Não foi possível carregar os servidores. {e}"))?;
        if resp.status != 200 {
            return Err(format!(
                "Não foi possível carregar os servidores: {}",
                resp.msg()
            ));
        }
        match resp.json {
            Some(Value::Array(guilds)) => Ok(guilds),
            _ => Ok(Vec::new()),
        }
    }

    fn completa(&mut self) {
        let lista = self.le_guilds().unwrap_or_default();
        let porid: HashMap<&str, &Value> = lista
            .iter()
            .map(|guild| (txt(guild, "id"), guild))
            .collect();
        for guild in &mut self.guilds {
            let Some(outra) = porid.get(txt(guild, "id")) else {
                continue;
            };
            for (chave, campo) in [
                ("online", "approximate_presence_count"),
                ("members", "approximate_member_count"),
            ] {
                if guild[chave].is_null() {
                    guild[chave] = outra[campo].clone();
                }
            }
        }
    }

    fn abre_conta(&mut self, user: &Value) -> Value {
        self.etapa("perfil");
        let uid = txt(user, "id");
        let mut perfil = None;
        if !uid.is_empty() {
            self.leitor.retoma(uid);
            perfil = self.leitor.le_ja(uid, "").ok();
        }
        let conta = conta(user, perfil.map(|perfil| perfil.cru).as_ref());
        self.conta = Some(conta.clone());
        conta
    }

    fn etapa(&self, etapa: &str) {
        self.manda(json!({ "type": "fase", "fase": etapa }));
    }

    fn recusa(&self, msg: &str) {
        self.manda(json!({ "type": "recusou", "msg": msg }));
    }
}

struct token {
    valor: String,
    bot: bool,
}

fn le_token(colado: &str) -> token {
    let colado = colado.trim().trim_matches('"').trim_matches('\'').trim();
    let sem = |prefixos: [&str; 2]| prefixos.iter().find_map(|p| colado.strip_prefix(p));
    let bot = sem(["Bot ", "bot "]);
    let valor = bot
        .or_else(|| sem(["Bearer ", "bearer "]))
        .unwrap_or(colado);
    token {
        valor: valor.chars().filter(|c| !c.is_whitespace()).collect(),
        bot: bot.is_some(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tokens() {
        let le = |colado| {
            let token = le_token(colado);
            (token.valor, token.bot)
        };
        assert_eq!(le("  \"abc.def\"  "), ("abc.def".to_string(), false));
        assert_eq!(le("Bot xyz"), ("xyz".to_string(), true));
        assert_eq!(le("Bearer xyz"), ("xyz".to_string(), false));
        assert_eq!(le(" \n"), (String::new(), false));
    }
}
