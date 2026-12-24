use super::guild::fase;
use super::lateral::{lateral, passo};
use super::plano::coleta;
use super::{erro, evento, grande, maxguilds};
use std::time::Instant;

const tolera: usize = 15;

const pedindo: &str = "Solicitando membros via Gateway (OP 8)…";
const lendo: &str = "Sincronizando membros via WebSocket…";
const buscando: &str = "Buscando membros offline via WebSocket (OP 8)…";
const aguarda: &str = "Aguardando o Discord liberar a lista completa…";

impl coleta {
    pub(super) fn admite(&mut self, agora: Instant) {
        loop {
            let ativas = || self.guilds.iter().filter(|guild| guild.lendo());
            let abertas = ativas().count();
            if abertas >= maxguilds || ativas().any(|guild| guild.sozinha) {
                return;
            }
            let prox = |so: bool| {
                self.guilds
                    .iter()
                    .position(|guild| guild.espera() && guild.sozinha == so)
            };
            let Some(i) = prox(true).or_else(|| prox(false)) else {
                return;
            };
            if self.guilds[i].sozinha && abertas > 0 {
                return;
            }
            if self.guilds[i].alvo.completa {
                self.guilds[i].fase = fase::completa;
                self.manda(i, evento::status(pedindo));
            } else {
                self.abre_lateral(i, agora);
            }
        }
    }

    pub(super) fn larga_completa(&mut self, i: usize, agora: Instant) {
        self.abre_lateral(i, agora);
        let guild = &self.guilds[i];
        let esconde = guild.alvo.membros > grande;
        if esconde && guild.volta.is_none() && guild.varre.is_none() {
            self.varrer(i);
        }
    }

    pub(super) fn avanca_lateral(&mut self, i: usize, agora: Instant) {
        let fase::lateral(lista) = &mut self.guilds[i].fase else {
            return;
        };
        let mais = match lista.confere(agora) {
            passo::espera => return,
            passo::fim => {
                match lista.largas() {
                    Some(true) => self.sabe.largas = Some(true),
                    Some(false) => {
                        lista.estreita();
                        self.sabe.largas = self.sabe.largas.or(Some(false));
                    }
                    None => {}
                }
                lista.planeja(agora)
            }
            passo::muda => lista.recua(&self.sabe) && lista.planeja(agora),
        };
        if !mais {
            self.fecha_lateral(i);
            if self.guilds[i].varre.is_some() {
                self.manda(i, evento::status(buscando));
            }
            self.resolve(i);
        }
    }

    pub(super) fn fecha_lateral(&mut self, i: usize) {
        if let fase::lateral(lista) = &self.guilds[i].fase {
            if lista.inscrita {
                self.fechar.push(i);
            }
            self.guilds[i].fase = fase::fechada;
        }
    }

    pub(super) fn resolve(&mut self, i: usize) {
        let guild = &mut self.guilds[i];
        if guild.pronta || !matches!(guild.fase, fase::fechada) {
            return;
        }
        let total = guild.alvo.membros;
        match &guild.varre {
            Some(varre)
                if guild.vistos.len() < total && (varre.abertas > 0 || guild.quer() != 0) => {}
            None if guild.vistos.len() + tolera < total => match guild.volta.take() {
                Some(volta) => {
                    guild.fase = fase::volta(volta);
                    self.manda(i, evento::status(aguarda));
                }
                None => {
                    self.varrer(i);
                    self.manda(i, evento::status(buscando));
                }
            },
            _ => self.termina(i, "gateway"),
        }
    }

    pub(super) fn termina(&mut self, i: usize, via: &'static str) {
        if self.guilds[i].pronta {
            return;
        }
        self.fecha_lateral(i);
        self.encerra(i);
        self.manda(
            i,
            evento::fim {
                via,
                total: self.guilds[i].vistos.len(),
            },
        );
    }

    pub(super) fn falha(&mut self, i: usize, erro: erro) {
        if !self.guilds[i].pronta {
            self.encerra(i);
            self.manda(i, evento::falha(erro));
        }
    }

    fn encerra(&mut self, i: usize) {
        self.guilds[i].pronta = true;
        self.guilds[i].fase = fase::fechada;
    }

    fn abre_lateral(&mut self, i: usize, agora: Instant) {
        self.fechar.retain(|&outra| outra != i);
        self.manda(i, evento::status(lendo));
        let mut lista = lateral::new(&self.guilds[i].alvo, &self.sabe);
        self.guilds[i].fase = if lista.planeja(agora) {
            fase::lateral(Box::new(lista))
        } else {
            fase::fechada
        };
    }
}
