use super::guild::{fase, guild};
use super::plano::coleta;
use crate::discord::op::{self, nonce};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub(super) const letras: [&str; 38] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s",
    "t", "u", "v", "w", "x", "y", "z", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "_", ".",
];
const todas: u64 = (1 << letras.len()) - 1;

pub(super) const maximo: usize = 100;
pub(super) const maxbusca: usize = 50;
const vivas: usize = 8;
const espera: Duration = Duration::from_millis(2_200);
const curta: Duration = Duration::from_millis(1_200);

pub struct varre {
    faltam: u64,
    pub abertas: usize,
    mudas: usize,
    pub ouvida: bool,
}

pub struct busca {
    letra: usize,
    guilds: Vec<usize>,
    motivo: motivo,
    achados: HashMap<usize, usize>,
    ouvida: Instant,
}

#[derive(Clone, Copy)]
enum motivo {
    primeira,
    mudas { ouvidas: usize, pedidas: usize },
    dividida { tinha: usize },
}

pub struct consulta {
    letra: usize,
    guilds: Vec<usize>,
    motivo: motivo,
}

impl busca {
    pub fn anota(&mut self, guild: usize, membros: usize, agora: Instant) {
        self.ouvida = agora;
        *self.achados.entry(guild).or_insert(0) += membros;
    }

    pub fn completa(&self) -> bool {
        self.achados.len() >= self.guilds.len()
    }

    fn total(&self) -> usize {
        self.achados.values().sum()
    }
}

impl guild {
    pub fn quer(&self) -> u64 {
        let cheia = self.pronta || self.vistos.len() >= self.alvo.membros;
        match &self.varre {
            Some(varre) if !cheia && (varre.ouvida || varre.mudas < vivas) => varre.faltam,
            _ => 0,
        }
    }
}

impl coleta {
    pub(super) fn varrer(&mut self, i: usize) {
        self.guilds[i].varre = Some(varre {
            faltam: todas,
            abertas: 0,
            mudas: 0,
            ouvida: false,
        });
    }

    pub(super) fn pede_busca(&mut self, agora: Instant) -> Option<Value> {
        let isola = self
            .guilds
            .iter()
            .any(|guild| guild.sozinha && !matches!(guild.fase, fase::fechada | fase::volta(_)));
        let pausada = self.volta.is_some_and(|ate| agora < ate);
        if isola || pausada || self.buscas.len() >= vivas {
            return None;
        }
        let prox = self.repetida().or_else(|| self.proxima())?;
        Some(self.busca(prox, agora))
    }

    pub(super) fn fecha_mudas(&mut self, agora: Instant) {
        let prazo = if self.sabe.calada { curta } else { espera };
        let mudas: Vec<String> = self
            .buscas
            .iter()
            .filter(|(_, busca)| agora.duration_since(busca.ouvida) >= prazo)
            .map(|(nonce, _)| nonce.clone())
            .collect();
        for nonce in mudas {
            self.fecha_busca(&nonce);
        }
    }

    pub(super) fn fecha_busca(&mut self, nonce: &str) {
        let Some(busca) = self.buscas.remove(nonce) else {
            return;
        };
        let mudas: Vec<usize> = busca
            .guilds
            .iter()
            .copied()
            .filter(|i| !busca.achados.contains_key(i))
            .collect();
        self.aprende(&busca, &mudas);
        self.repete_mudas(&busca, mudas);
        self.repete_dividida(&busca);
        self.solta(&busca.guilds);
        if let ([i], true) = (&busca.guilds[..], busca.achados.is_empty()) {
            if let Some(varre) = &mut self.guilds[*i].varre {
                varre.mudas += 1;
            }
        }
    }

    pub(super) fn refaz(&mut self, nonce: &str) {
        let Some(busca) = self.buscas.remove(nonce) else {
            return;
        };
        self.devolve(busca.letra, &busca.guilds);
        self.solta(&busca.guilds);
    }

    pub(super) fn desiste(&mut self) {
        self.repetir.clear();
        for varre in self
            .guilds
            .iter_mut()
            .filter_map(|guild| guild.varre.as_mut())
        {
            varre.faltam = 0;
            varre.abertas = 0;
        }
    }

    fn repetida(&mut self) -> Option<consulta> {
        while let Some(consulta {
            letra,
            guilds,
            motivo,
        }) = self.repetir.pop_front()
        {
            let resolvida = matches!(motivo, motivo::dividida { .. }) && self.sabe.porguild;
            let (mut guilds, sobram): (Vec<_>, Vec<_>) = guilds
                .into_iter()
                .partition(|&i| !resolvida && !self.guilds[i].pronta);
            self.solta(&sobram);
            if guilds.len() > self.sabe.porbusca {
                let resto = guilds.split_off(self.sabe.porbusca);
                self.repetir.push_front(consulta {
                    letra,
                    guilds: resto,
                    motivo,
                });
            }
            if !guilds.is_empty() {
                return Some(consulta {
                    letra,
                    guilds,
                    motivo,
                });
            }
        }
        None
    }

    fn proxima(&mut self) -> Option<consulta> {
        let querem: Vec<u64> = self.guilds.iter().map(guild::quer).collect();
        let letra = querem.iter().find(|faltam| **faltam != 0)?.trailing_zeros() as usize;
        let guilds: Vec<usize> = (0..querem.len())
            .filter(|&i| querem[i] & (1 << letra) != 0)
            .take(self.sabe.porbusca)
            .collect();
        for &i in &guilds {
            if let Some(varre) = &mut self.guilds[i].varre {
                varre.faltam &= !(1 << letra);
                varre.abertas += 1;
            }
        }
        Some(consulta {
            letra,
            guilds,
            motivo: motivo::primeira,
        })
    }

    fn busca(
        &mut self,
        consulta {
            letra,
            guilds,
            motivo,
        }: consulta,
        agora: Instant,
    ) -> Value {
        let nonce = nonce("pf");
        let ids: Vec<&str> = guilds
            .iter()
            .map(|&i| self.guilds[i].alvo.gid.as_str())
            .collect();
        let pedido = json!({
            "op": op::membros,
            "d": {
                "guild_id": ids,
                "query": letras[letra],
                "limit": maximo,
                "presences": false,
                "nonce": nonce
            }
        });
        self.buscas.insert(
            nonce,
            busca {
                letra,
                guilds,
                motivo,
                achados: HashMap::new(),
                ouvida: agora,
            },
        );
        pedido
    }

    fn aprende(&mut self, busca: &busca, mudas: &[usize]) {
        let ouvida = |&i: &usize| {
            self.guilds[i]
                .varre
                .as_ref()
                .is_some_and(|varre| varre.ouvida)
        };
        let respondem = mudas.iter().all(ouvida);
        let respostas = busca.achados.len();
        let total = busca.total();
        let sabe = &mut self.sabe;
        sabe.juntas |= respostas > 1;
        sabe.porguild |= respostas > 1 && total > maximo;
        match busca.motivo {
            motivo::dividida { tinha } if total > tinha => sabe.porbusca = 1,
            motivo::mudas { ouvidas, pedidas } if respostas > 0 && ouvidas > 0 => {
                if ouvidas * 2 < pedidas {
                    sabe.porbusca = sabe.porbusca.min(ouvidas);
                }
            }
            motivo::mudas { ouvidas, .. } if respostas == 0 => {
                sabe.calada |= ouvidas > 0 || respondem;
            }
            _ => {}
        }
    }

    fn repete_mudas(&mut self, busca: &busca, mudas: Vec<usize>) {
        if mudas.is_empty() || self.sabe.calada {
            return;
        }
        let (ouvidas, pedidas) = (busca.achados.len(), busca.guilds.len());
        match busca.motivo {
            motivo::primeira if ouvidas == 0 && pedidas > 1 && !self.sabe.juntas => {
                self.sabe.porbusca = self.sabe.porbusca.min(pedidas / 2);
                self.devolve(busca.letra, &mudas);
            }
            motivo::primeira => self.repete(busca.letra, mudas, motivo::mudas { ouvidas, pedidas }),
            motivo::mudas { .. } if ouvidas > 0 => self.devolve(busca.letra, &mudas),
            _ => {}
        }
    }

    fn repete_dividida(&mut self, busca: &busca) {
        let talvez = busca.achados.len() > 1 && busca.total() == maximo;
        if !talvez || self.sabe.porguild {
            return;
        }
        for (&i, &tinha) in busca.achados.iter().filter(|(_, tinha)| **tinha < maximo) {
            self.repete(busca.letra, vec![i], motivo::dividida { tinha });
        }
    }

    fn repete(&mut self, letra: usize, guilds: Vec<usize>, motivo: motivo) {
        for &i in &guilds {
            if let Some(varre) = &mut self.guilds[i].varre {
                varre.abertas += 1;
            }
        }
        self.repetir.push_back(consulta {
            letra,
            guilds,
            motivo,
        });
    }

    fn devolve(&mut self, letra: usize, guilds: &[usize]) {
        for &i in guilds {
            if let Some(varre) = &mut self.guilds[i].varre {
                varre.faltam |= 1 << letra;
            }
        }
    }

    fn solta(&mut self, guilds: &[usize]) {
        for &i in guilds {
            if let Some(varre) = &mut self.guilds[i].varre {
                varre.abertas = varre.abertas.saturating_sub(1);
            }
        }
    }
}
