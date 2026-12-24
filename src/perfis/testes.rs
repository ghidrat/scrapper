use super::*;
use crate::perfis::fila::leitores;
use serde_json::json;

const inicio: i64 = 1_766_000_000_000;
const ida: i64 = 180;
const castigo: i64 = hora;

struct discord {
    porminuto: usize,
    porhora: usize,
    paciencia: usize,
    janela: (i64, usize),
    aceitos: VecDeque<i64>,
    calado: i64,
    recusas: Vec<i64>,
}

impl discord {
    fn new(porminuto: usize, porhora: usize) -> Self {
        Self {
            porminuto,
            porhora,
            paciencia: 5,
            janela: (0, 0),
            aceitos: VecDeque::new(),
            calado: 0,
            recusas: Vec::new(),
        }
    }

    fn responde(&mut self, agora: i64) -> resp {
        if agora < self.calado {
            return self.recusa(self.calado - agora);
        }
        if agora - self.janela.0 >= minuto {
            self.janela = (agora, 0);
        }
        self.aceitos.retain(|t| agora - t < hora);
        if self.aceitos.len() >= self.porhora || self.recusas.len() >= self.paciencia {
            self.recusas.clear();
            self.calado = agora + castigo;
            return self.recusa(castigo);
        }
        if self.janela.1 >= self.porminuto {
            return self.recusa(self.janela.0 + minuto - agora);
        }
        self.janela.1 += 1;
        self.aceitos.push_back(agora);
        resp(200, None)
    }

    fn recusa(&mut self, pausa: i64) -> resp {
        self.recusas.push(pausa);
        resp(429, Some(pausa))
    }
}

fn resp(status: u16, pausa: Option<i64>) -> resp {
    resp {
        status,
        json: None,
        pausa: pausa.map(|ms| Duration::from_millis(ms as u64)),
    }
}

fn le(ritmo: &mut ritmo, discord: &mut discord, modo: modo, quantos: usize, inicial: i64) -> i64 {
    let (mut agora, mut lidos) = (inicial, 0);
    let mut voando: VecDeque<(i64, resp)> = VecDeque::new();
    while lidos < quantos {
        let mut quando = i64::MAX;
        while voando.len() < leitores && lidos + voando.len() < quantos && quando == i64::MAX {
            match ritmo.entra(agora, quem::scan, modo) {
                vez::vai => voando.push_back((agora + ida, discord.responde(agora + ida / 2))),
                vez::espera(falta) => quando = agora + falta.as_millis() as i64,
                vez::nunca(motivo) => panic!("{motivo}"),
            }
        }
        if voando.front().is_none_or(|(chega, _)| *chega > quando) {
            agora = quando;
            continue;
        }
        let (chega, resp) = voando.pop_front().unwrap();
        agora = chega;
        ritmo.sai(agora, &resp);
        lidos += usize::from(resp.status == 200);
    }
    agora - inicial
}

#[test]
fn modos_antigos() {
    let modo = |prefs| modo::le(&prefs);
    assert_eq!(modo(json!({ "workers": 2 })), modo::lento);
    assert_eq!(modo(json!({ "workers": 4 })), modo::padrao);
    assert_eq!(modo(json!({ "workers": 6 })), modo::rapido);
    assert_eq!(modo(json!({})), modo::padrao);
    assert_eq!(modo(json!({ "workers": 6, "speed": "slow" })), modo::lento);
    for m in [modo::lento, modo::padrao, modo::rapido] {
        assert_eq!(modo(json!({ "speed": m.nome() })), m);
    }
}

#[test]
fn sem_recusa() {
    for (modo, mins, porhora) in [
        (modo::lento, 550, 300),
        (modo::padrao, 93, 1_600),
        (modo::rapido, 46, 3_100),
    ] {
        let (mut ritmo, mut discord) = (ritmo::default(), discord::new(60, porhora));
        let levou = le(&mut ritmo, &mut discord, modo, 2_317, inicio);
        assert!(discord.recusas.is_empty(), "{modo:?}: recusado");
        assert!(
            (levou - mins * minuto).abs() < minuto,
            "{modo:?}: {} min",
            levou / minuto
        );
        let previsto = ritmo::default().previsao(inicio, modo, 2_317).leva;
        assert!(
            (levou - previsto).abs() < 10 * seg,
            "{modo:?}: {} s de diferença",
            (levou - previsto) / seg
        );
    }
}

#[test]
fn limite_menor() {
    for porminuto in [50, 35, 20] {
        let (mut ritmo, mut discord) = (ritmo::default(), discord::new(porminuto, usize::MAX));
        let levou = le(&mut ritmo, &mut discord, modo::rapido, 600, inicio);
        assert!(
            discord.recusas.iter().all(|&pausa| pausa <= minuto),
            "{porminuto}: calado por uma hora"
        );
        assert!(
            discord.recusas.len() <= 4,
            "{porminuto}: {} recusas",
            discord.recusas.len()
        );
        assert!(
            levou < 600 * minuto / porminuto as i64 * 3 / 2,
            "{porminuto}: {} min",
            levou / minuto
        );
        let antes = discord.recusas.len();
        le(&mut ritmo, &mut discord, modo::rapido, 100, inicio + levou);
        assert_eq!(discord.recusas.len(), antes, "{porminuto}: não aprendeu");
    }
}

#[test]
fn aprende_uma_vez() {
    let (mut ritmo, mut agora) = (ritmo::default(), inicio);
    while ritmo.pausas < maxpausa {
        if ritmo.entra(agora, quem::scan, modo::padrao) == vez::vai {
            ritmo.sai(
                agora,
                &if agora < inicio + minuto {
                    resp(200, None)
                } else {
                    resp(429, Some(8 * seg))
                },
            );
        }
        agora += 100;
    }
    assert_eq!(ritmo.limite(), maximo / 2);
}

#[test]
fn cota_vence() {
    let metade = cota {
        porminuto: maximo / 2,
        ate: inicio + hora,
    };
    let ritmo = ritmo {
        cota: Some(metade),
        ..ritmo::default()
    };
    let leva = ritmo.previsao(inicio, modo::rapido, 4_500).leva;
    assert!(
        (leva - 120 * minuto).abs() < 2 * minuto,
        "{} min",
        leva / minuto
    );
}

#[test]
fn pessoa_primeiro() {
    let (mut ritmo, mut discord) = (ritmo::default(), discord::new(60, usize::MAX));
    let mut esperou = 0;
    for passo in 0..3 * minuto / 10 {
        let agora = inicio + passo * 10;
        if ritmo.entra(agora, quem::scan, modo::padrao) == vez::vai {
            ritmo.sai(agora, &discord.responde(agora));
        }
        if passo % 700 == 350 {
            esperou += usize::from(ritmo.entra(agora, quem::pessoa, modo::padrao) != vez::vai);
            ritmo.sai(agora, &discord.responde(agora));
        }
    }
    assert!(esperou == 0 && discord.recusas.is_empty());
}

#[test]
fn hora_cheia() {
    let (mut ritmo, mut agora) = (ritmo::default(), inicio);
    for _ in 0..500 {
        while let vez::espera(falta) = ritmo.entra(agora, quem::scan, modo::padrao) {
            agora += falta.as_millis() as i64;
        }
        ritmo.sai(agora, &resp(200, None));
    }
    let doscan = ritmo.entra(agora, quem::scan, modo::lento);
    assert!(matches!(doscan, vez::espera(falta) if falta.as_secs() > 30 * 60));
    assert_eq!(ritmo.entra(agora, quem::pessoa, modo::lento), vez::vai);
}

#[test]
fn avisa_uma_vez() {
    for pausas in [[50 * seg, hora, hora], [hora, hora, 50 * seg]] {
        let mut ritmo = ritmo::default();
        for _ in pausas {
            ritmo.entra(inicio, quem::pessoa, modo::rapido);
        }
        let avisos = pausas
            .iter()
            .filter(|&&pausa| ritmo.sai(inicio + ida, &resp(429, Some(pausa))))
            .count();
        assert_eq!(avisos, 1);
    }
}

#[test]
fn pausa_no_disco() {
    let (mut ritmo, mut discord) = (ritmo::default(), discord::new(60, 100));
    let mut agora = inicio;
    while discord.recusas.is_empty() {
        if ritmo.entra(agora, quem::scan, modo::rapido) == vez::vai {
            let resp = discord.responde(agora);
            assert_eq!(ritmo.sai(agora, &resp), resp.status == 429);
        }
        agora += 100;
    }
    let mut outro = reabre(&ritmo);
    let vez::espera(falta) = outro.entra(agora + minuto, quem::pessoa, modo::padrao) else {
        panic!("insistiu na pausa")
    };
    assert!(
        (hora - 2 * minuto..hora).contains(&(falta.as_millis() as i64)),
        "{} min",
        falta.as_secs() / 60
    );

    let depois = agora + hora + seg;
    le(
        &mut outro,
        &mut discord {
            porhora: 300,
            ..discord
        },
        modo::lento,
        600,
        depois,
    );
    assert!(outro.pausas == 0 && outro.ate < depois);
}

#[test]
fn relogio_adiantado() {
    for adiante in [3 * hora, 30 * 24 * hora] {
        let mut ritmo = ritmo::default();
        for pausa in [50 * seg, hora] {
            ritmo.entra(inicio + adiante, quem::pessoa, modo::lento);
            ritmo.sai(inicio + adiante, &resp(429, Some(pausa)));
        }
        let mut outro = reabre(&ritmo);
        let quando = outro.entra(inicio, quem::pessoa, modo::lento);
        assert_eq!(
            quando,
            vez::espera(Duration::from_millis((hora + folga) as u64))
        );
        assert!(outro.cota.is_some_and(|cota| cota.ate <= inicio + hora));
    }
}

#[test]
fn desiste() {
    let recusa = |ritmo: &mut ritmo, agora: &mut i64, resp: resp| {
        while let vez::espera(falta) = ritmo.entra(*agora, quem::pessoa, modo::padrao) {
            *agora += falta.as_millis() as i64;
        }
        ritmo.sai(*agora, &resp);
    };
    let mut agora = inicio;
    let mut ritmo = ritmo::default();
    for _ in 0..maxpausa {
        recusa(&mut ritmo, &mut agora, resp(429, Some(5 * seg)));
    }
    agora += minuto;
    assert_eq!(ritmo.entra(agora, quem::pessoa, modo::padrao), vez::vai);
    for _ in 0..2 {
        assert!(matches!(
            ritmo.entra(agora, quem::scan, modo::padrao),
            vez::nunca(_)
        ));
    }
    ritmo.comeca();
    assert_eq!(
        ritmo.entra(agora + minuto, quem::scan, modo::padrao),
        vez::vai
    );

    let mut ritmo = ritmo::default();
    for _ in 0..maxnega {
        recusa(&mut ritmo, &mut agora, resp(403, None));
    }
    assert!(matches!(
        ritmo.entra(agora + minuto, quem::scan, modo::padrao),
        vez::nunca(_)
    ));
}

fn reabre(ritmo: &ritmo) -> ritmo {
    serde_json::from_str(&serde_json::to_string(ritmo).unwrap()).unwrap()
}
