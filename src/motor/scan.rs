use super::motor;
use crate::discord::txt;
use crate::gate::sinal;
use crate::perfis::{falha, raia};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const espera: Duration = Duration::from_millis(80);
const passo: Duration = Duration::from_millis(350);
const salvar: Duration = Duration::from_secs(60);
const curto: usize = 4;

pub struct scan {
    pub tinha: usize,
    raia: raia,
    pedidos: usize,
    lidos: usize,
    falhas: usize,
    erro: Option<String>,
}

impl scan {
    pub fn pede(&mut self, membro: &Value, gid: &str) {
        self.pede_em(nivel(membro), membro, gid);
    }

    fn pede_em(&mut self, nivel: usize, membro: &Value, gid: &str) {
        self.pedidos += 1;
        self.raia.pede(nivel, txt(membro, "id"), gid);
    }

    fn total(&self) -> usize {
        self.tinha + self.pedidos
    }

    fn feitos(&self) -> usize {
        self.tinha + self.lidos
    }

    fn acabou(&self) -> bool {
        self.feitos() >= self.total() || self.erro.is_some()
    }
}

impl motor {
    pub(super) fn abre_scan(&self) -> Option<scan> {
        if self.demo || !self.pessoal() {
            return None;
        }
        Some(scan {
            tinha: 0,
            raia: raia::abre(&self.leitor),
            pedidos: 0,
            lidos: 0,
            falhas: 0,
            erro: None,
        })
    }

    pub(super) fn comeca_scan(&mut self, uids: Option<Vec<String>>, denovo: bool, parou: &sinal) {
        let quais: HashSet<String> = uids.into_iter().flatten().collect();
        let membros = &self.lista.membros;
        let lido = |i: &usize| membros[*i]["enriched"] == true;
        let mut alvos: Vec<usize> = (0..membros.len())
            .filter(|&i| quais.is_empty() || quais.contains(txt(&membros[i], "id")))
            .collect();
        if !denovo {
            alvos.retain(|i| !lido(i) && (!quais.is_empty() || membros[*i]["bot"] != true));
        }
        if self.demo {
            return self.scan_demo(alvos, parou);
        }
        let Some(mut scan) = self.abre_scan() else {
            return self.scan_erro("O Discord não libera perfis completos para token de bot.");
        };
        if denovo {
            self.pede_antigas(&mut alvos, &mut scan);
        } else {
            self.pede_novas(&alvos, &mut scan);
        }
        self.envia();
        self.segue_scan(scan, parou);
    }

    fn pede_antigas(&self, alvos: &mut [usize], scan: &mut scan) {
        let par = |i: usize| {
            let membro = &self.lista.membros[i];
            (membro, self.lista.guild_de(membro))
        };
        alvos.sort_by_cached_key(|&i| {
            let (membro, gid) = par(i);
            self.ctx.cache.hora(gid, txt(membro, "id"))
        });
        for (membro, gid) in alvos.iter().map(|&i| par(i)) {
            scan.pede_em(0, membro, gid);
        }
    }

    fn pede_novas(&mut self, alvos: &[usize], scan: &mut scan) {
        for &i in alvos {
            let membro = &self.lista.membros[i];
            let gid = self.lista.guild_de(membro);
            let Some(campos) = self.ctx.cache.acha(gid, membro) else {
                scan.pede(membro, gid);
                continue;
            };
            scan.tinha += 1;
            let uid = txt(membro, "id").to_string();
            self.lista.poe_perfil(&uid, &campos);
        }
    }

    pub(super) fn recebe(&mut self, scan: &mut scan) {
        while let Ok((uid, resp)) = scan.raia.respostas.try_recv() {
            self.anota(scan, &uid, resp);
        }
    }

    pub(super) fn segue_scan(&mut self, mut scan: scan, parou: &sinal) {
        scan.raia.fecha();
        let gid = self.lista.id.clone();
        let total = scan.total();
        self.manda(json!({ "type": "scan", "gid": gid, "total": total, "lidos": scan.feitos() }));
        let mut ultimo = Instant::now();
        let mut salvou = Instant::now();
        while !scan.acabou() && !parou() {
            match scan.raia.respostas.recv_timeout(espera) {
                Ok((uid, resp)) => self.anota(&mut scan, &uid, resp),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            let intervalo = if self.lista.tem_campos() {
                self.lista.intervalo()
            } else {
                passo
            };
            if ultimo.elapsed() >= intervalo {
                ultimo = Instant::now();
                self.envia();
                self.andamento(&scan);
            }
            if salvou.elapsed() >= salvar {
                salvou = Instant::now();
                self.salva();
            }
        }
        if let Some(msg) = &scan.erro {
            self.scan_erro(msg);
        }
        let (feitos, parado) = (scan.feitos() - scan.falhas, parou());
        drop(scan);
        self.salva();
        self.envia();
        self.manda(json!({
            "type": "scanfim", "gid": gid, "feitos": feitos, "total": total, "parou": parado
        }));
    }

    fn anota(&mut self, scan: &mut scan, uid: &str, resp: Result<Arc<Value>, falha>) {
        match resp {
            Ok(campos) => self.lista.poe_perfil(uid, &campos),
            Err(falha::conta(msg)) => {
                scan.erro.get_or_insert(msg);
                return;
            }
            Err(falha::parou | falha::perfil(_)) => scan.falhas += 1,
        }
        scan.lidos += 1;
    }

    fn andamento(&self, scan: &scan) {
        let (feitos, total) = (scan.feitos(), scan.total());
        let previsao = self.leitor.previsao(total - feitos);
        self.manda(json!({
            "type": "anda",
            "gid": self.lista.id,
            "feitos": feitos,
            "total": total,
            "resta": previsao.resta,
            "volta": previsao.volta,
            "caiu": self.leitor.caiu(),
        }));
    }

    fn scan_erro(&self, msg: &str) {
        self.manda(json!({ "type": "scanerro", "gid": self.lista.id, "msg": msg }));
    }

    fn salva(&self) {
        let leitor = self.leitor.clone();
        thread::spawn(move || leitor.salva());
    }
}

fn nivel(membro: &Value) -> usize {
    let tem = |chave: &str| membro[chave].is_string();
    let gif = txt(membro, "avatar_url").contains(".gif");
    if tem("boosting_since") || tem("banner_url") || gif {
        0
    } else if membro["public_flags"].as_u64().unwrap_or(0) != 0 || membro["has_any_badges"] == true
    {
        1
    } else if membro["username"]
        .as_str()
        .is_some_and(|nome| nome.chars().count() <= curto)
    {
        2
    } else {
        3
    }
}
