use super::busca::{letras, maximo};
use super::lateral::bloco;
use super::pedidos::carona;
use super::plano::caiu;
use super::*;
use serde_json::json;
use std::collections::HashSet;
use std::sync::mpsc;
use std::time::{Duration, Instant};

const ida: Duration = Duration::from_millis(140);
const passo: Duration = Duration::from_millis(10);
const religa: Duration = Duration::from_secs(1);
const limite: Duration = Duration::from_secs(3_600);
const maxmsg: usize = 4_096;

type fins = Vec<Option<Result<&'static str, erro>>>;

#[derive(Clone, Default)]
struct regras {
    ignora: bool,
    corta: bool,
    avulsa: bool,
    respondidas: Option<usize>,
    aceitas: Option<usize>,
    divide: bool,
    calado: bool,
    recusa: bool,
    porcanal: bool,
    perdidas: Vec<usize>,
    mudas: Vec<&'static str>,
    derrubam: Vec<&'static str>,
}

struct falsa {
    id: String,
    minha: bool,
    gente: Vec<pessoa>,
}

struct pessoa {
    nome: String,
    online: bool,
}

impl falsa {
    fn new(id: &str, membros: usize, online: usize) -> Self {
        let letra = 9 + membros % 30;
        let nome = |n: usize| format!("{}{id}{n}", letras[(n * 7 + n / letra) % letra]);
        let gente = (0..membros)
            .map(|n| pessoa {
                nome: nome(n),
                online: n < online,
            })
            .collect();
        Self {
            id: id.to_string(),
            minha: false,
            gente,
        }
    }

    fn dona(id: &str, membros: usize, online: usize) -> Self {
        Self {
            minha: true,
            ..Self::new(id, membros, online)
        }
    }

    fn membro(&self, n: usize) -> Value {
        json!({ "user": { "id": format!("{}:{n}", self.id), "username": self.gente[n].nome } })
    }

    fn listados(&self) -> Vec<usize> {
        let esconde = self.gente.len() > grande;
        (0..self.gente.len())
            .filter(|&n| self.gente[n].online || !esconde)
            .collect()
    }

    fn comecam(&self, q: &str) -> Vec<usize> {
        (0..self.gente.len())
            .filter(|&n| self.gente[n].nome.starts_with(q))
            .take(maximo)
            .collect()
    }

    fn alcance(&self) -> usize {
        if self.minha {
            return self.gente.len();
        }
        let buscados = letras.iter().flat_map(|letra| self.comecam(letra));
        self.listados()
            .into_iter()
            .chain(buscados)
            .collect::<HashSet<usize>>()
            .len()
    }

    fn alvo(&self) -> alvo {
        alvo {
            gid: self.id.clone(),
            completa: self.minha,
            cega: false,
            canais: (0..5).map(|canal| format!("{}#{canal}", self.id)).collect(),
            membros: self.gente.len(),
            palpite: self.gente.len().max(500) + 2,
            sabidos: Vec::new(),
            dono: None,
        }
    }
}

struct resposta {
    quando: Instant,
    ev: &'static str,
    dados: Value,
}

struct discord<'a> {
    guilds: &'a [falsa],
    regras: regras,
    respostas: Vec<resposta>,
    conta: usize,
    recusadas: HashSet<String>,
}

impl discord<'_> {
    fn guild(&self, id: &str) -> &falsa {
        self.guilds.iter().find(|guild| guild.id == id).unwrap()
    }

    fn responde(&mut self, quando: Instant, ev: &'static str, dados: Value) {
        self.conta += 1;
        if !self.regras.perdidas.contains(&self.conta) {
            let atraso = Duration::from_millis(self.conta as u64 % 7);
            self.respostas.push(resposta {
                quando: quando + atraso,
                ev,
                dados,
            });
        }
    }

    fn vencidas(&mut self, agora: Instant) -> Vec<resposta> {
        let (prontas, depois) = self
            .respostas
            .drain(..)
            .partition(|resposta| resposta.quando <= agora);
        self.respostas = depois;
        prontas
    }

    fn aceita(&mut self, msg: &Value, agora: Instant) -> bool {
        assert!(msg.to_string().len() <= maxmsg, "pedido grande demais");
        let quando = agora + ida;
        let dados = &msg["d"];
        match msg["op"].as_u64() {
            Some(37) if !self.regras.avulsa => {
                let subs = dados["subscriptions"].as_object().unwrap();
                subs.iter().all(|(id, sub)| self.assina(id, sub, quando))
            }
            Some(14) if self.regras.avulsa => {
                self.assina(dados["guild_id"].as_str().unwrap(), dados, quando)
            }
            Some(8) => {
                self.busca(dados, quando);
                true
            }
            _ => true,
        }
    }

    fn assina(&mut self, id: &str, sub: &Value, quando: Instant) -> bool {
        let canais = sub["channels"].as_object().unwrap();
        if self.regras.derrubam.contains(&id) && !canais.is_empty() {
            return false;
        }
        if self.regras.mudas.contains(&id) {
            return true;
        }
        for (canal, faixas) in canais {
            for faixa in faixas.as_array().unwrap() {
                let vaga = |i: usize| faixa[i].as_u64().unwrap() as usize;
                self.envia(id, canal, vaga(0), vaga(1), quando);
            }
        }
        true
    }

    fn envia(&mut self, id: &str, canal: &str, a: usize, z: usize, quando: Instant) {
        let larga = z - a >= bloco;
        if larga && self.regras.ignora {
            return;
        }
        let z = if larga && self.regras.corta { a } else { z };
        let listados = self.guild(id).listados();
        let vagas = listados.len() + 1;
        let grupos = json!([{ "id": "online", "count": listados.len() }]);
        let lista = if self.regras.porcanal {
            canal
        } else {
            "everyone"
        };
        for inicio in (a..=z).step_by(bloco).filter(|&inicio| inicio < vagas) {
            let itens: Vec<Value> = (inicio..(inicio + bloco).min(vagas))
                .map(|vaga| match vaga {
                    0 => json!({ "group": grupos[0] }),
                    _ => json!({ "member": self.guild(id).membro(listados[vaga - 1]) }),
                })
                .collect();
            let op = json!({ "op": "SYNC", "range": [inicio, inicio + bloco - 1], "items": itens });
            let dados = json!({ "guild_id": id, "id": lista, "groups": grupos, "ops": [op] });
            self.responde(quando, "GUILD_MEMBER_LIST_UPDATE", dados);
        }
    }

    fn busca(&mut self, dados: &Value, quando: Instant) {
        let ids: Vec<&str> = dados["guild_id"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect();
        let (q, nonce) = (dados["query"].as_str().unwrap(), &dados["nonce"]);
        if self
            .regras
            .aceitas
            .is_some_and(|aceitas| ids.len() > aceitas)
        {
            return;
        }
        let ouvidas = self.regras.respondidas.unwrap_or(usize::MAX);
        let mut cabe = if self.regras.divide {
            maximo
        } else {
            usize::MAX
        };
        for id in ids.into_iter().take(ouvidas) {
            let completa = q.is_empty();
            if self.regras.mudas.contains(&id) || (completa && !self.guild(id).minha) {
                continue;
            }
            if completa && self.regras.recusa && self.recusadas.insert(id.to_string()) {
                let meta = json!({ "guild_id": id, "nonce": nonce });
                self.responde(
                    quando,
                    "RATE_LIMITED",
                    json!({ "opcode": 8, "retry_after": 21.5, "meta": meta }),
                );
                continue;
            }
            let todos = || (0..self.guild(id).gente.len()).collect();
            let mut achados: Vec<usize> = if completa {
                todos()
            } else {
                self.guild(id).comecam(q)
            };
            achados.truncate(cabe);
            cabe -= achados.len();
            if !achados.is_empty() || !self.regras.calado {
                self.manda(id, &achados, nonce, quando);
            }
        }
    }

    fn manda(&mut self, id: &str, achados: &[usize], nonce: &Value, quando: Instant) {
        let qtd = achados.len().div_ceil(1_000).max(1);
        for num in 0..qtd {
            let parte = achados.iter().skip(num * 1_000).take(1_000);
            let membros: Vec<Value> = parte.map(|&n| self.guild(id).membro(n)).collect();
            let dados = json!({
                "guild_id": id, "members": membros, "nonce": nonce, "chunk_index": num, "chunk_count": qtd
            });
            self.responde(quando, "GUILD_MEMBERS_CHUNK", dados);
        }
    }
}

struct rodada {
    membros: Vec<HashSet<String>>,
    fins: fins,
    pedidos: usize,
    segs: f64,
    quedas: usize,
    sabe: sabe,
}

impl rodada {
    fn new(guilds: &[falsa], regras: regras) -> Self {
        let (eventos, recebe) = mpsc::channel();
        let alvos = guilds.iter().map(falsa::alvo).collect();
        let mut coleta = coleta::new(alvos, sabe::default(), eventos);
        let mut discord = discord {
            guilds,
            regras,
            respostas: Vec::new(),
            conta: 0,
            recusadas: HashSet::new(),
        };
        let inicio = Instant::now();
        let mut agora = inicio;
        let mut envios: Vec<Instant> = Vec::new();
        let mut quedas = 0;
        while !coleta.acabou() {
            assert!(agora - inicio < limite, "não acaba");
            for resposta { ev, dados, .. } in discord.vencidas(agora) {
                match ev {
                    "GUILD_MEMBER_LIST_UPDATE" => coleta.novidade(dados, agora),
                    "GUILD_MEMBERS_CHUNK" => coleta.parte(dados, agora),
                    _ => coleta.freio(&dados, agora),
                }
            }
            coleta.avanca(agora);
            while envios
                .iter()
                .filter(|quando| agora - **quando < Duration::from_secs(60))
                .count()
                < cota
            {
                let Some(msg) = coleta.proximo(agora) else {
                    break;
                };
                envios.push(agora);
                if !discord.aceita(&msg, agora) {
                    discord.respostas.clear();
                    quedas += 1;
                    agora += religa;
                    coleta.queda();
                    break;
                }
            }
            agora += passo;
        }
        let sabe = coleta.sabe;
        drop(coleta);
        let (membros, fins) = Self::resultado(guilds.len(), recebe);
        Self {
            membros,
            fins,
            pedidos: envios.len(),
            segs: (agora - inicio).as_secs_f64(),
            quedas,
            sabe,
        }
    }

    fn resultado(guilds: usize, eventos: eventos) -> (Vec<HashSet<String>>, fins) {
        let mut membros = vec![HashSet::new(); guilds];
        let mut fins = vec![None; guilds];
        for (i, ev) in eventos {
            assert!(fins[i].is_none(), "evento depois do fim");
            match ev {
                evento::membros(lista) => {
                    for membro in lista {
                        assert!(
                            membros[i].insert(membro["user"]["id"].as_str().unwrap().to_string()),
                            "veio duas vezes"
                        );
                    }
                }
                evento::fim { via, total } => {
                    assert_eq!(total, membros[i].len());
                    fins[i] = Some(Ok(via));
                }
                evento::falha(erro) => fins[i] = Some(Err(erro)),
                _ => {}
            }
        }
        (membros, fins)
    }

    fn confere(&self, caso: &str, i: usize, guild: &falsa) {
        assert!(
            matches!(self.fins[i], Some(Ok(_))),
            "{caso}: {} acabou em {:?}",
            guild.id,
            self.fins[i]
        );
        assert_eq!(
            self.membros[i].len(),
            guild.alcance(),
            "{caso}: membros de {}",
            guild.id
        );
    }

    fn confere_todas(&self, caso: &str, guilds: &[falsa]) {
        for (i, guild) in guilds.iter().enumerate() {
            self.confere(caso, i, guild);
        }
    }
}

fn algumas(qtd: usize) -> Vec<falsa> {
    let tamanhos = [
        (300, 90),
        (6_000, 900),
        (40, 40),
        (14_000, 7_300),
        (2_500, 400),
    ];
    let guild = |n: usize| {
        let (membros, online) = tamanhos[n % tamanhos.len()];
        falsa::new(&format!("g{n}"), membros + n, online)
    };
    (0..qtd).map(guild).collect()
}

#[test]
fn muitas_guilds() {
    let guilds = algumas(60);
    let r = rodada::new(&guilds, regras::default());
    r.confere_todas("60 guilds", &guilds);
    assert!(r.pedidos < cota, "{} pedidos", r.pedidos);
    assert!(r.segs < 15.0, "{} s", r.segs);
    assert_eq!(r.quedas, 0);
    assert!(r.sabe.grupo && r.sabe.porguild);
    assert_eq!(r.sabe.largas, Some(true));
}

#[test]
fn variacoes() {
    let regras = regras::default;
    let casos = [
        (
            "sem faixas largas",
            regras {
                ignora: true,
                ..regras()
            },
        ),
        (
            "faixas largas cortadas",
            regras {
                corta: true,
                ..regras()
            },
        ),
        (
            "só inscrição avulsa",
            regras {
                avulsa: true,
                ..regras()
            },
        ),
        (
            "uma guild por busca",
            regras {
                respondidas: Some(1),
                ..regras()
            },
        ),
        (
            "três guilds por busca",
            regras {
                respondidas: Some(3),
                ..regras()
            },
        ),
        (
            "busca de até 4 guilds",
            regras {
                aceitas: Some(4),
                ..regras()
            },
        ),
        (
            "um limite para a busca toda",
            regras {
                divide: true,
                ..regras()
            },
        ),
        (
            "calado quando não acha",
            regras {
                calado: true,
                ..regras()
            },
        ),
        (
            "uma guild por busca, se achar",
            regras {
                respondidas: Some(1),
                calado: true,
                ..regras()
            },
        ),
        (
            "poucas guilds, um limite",
            regras {
                aceitas: Some(6),
                divide: true,
                ..regras()
            },
        ),
        (
            "uma lista por canal",
            regras {
                porcanal: true,
                ..regras()
            },
        ),
        (
            "respostas perdidas",
            regras {
                perdidas: vec![1, 7, 20, 21, 40, 77, 90, 91, 120, 200, 300],
                ..regras()
            },
        ),
    ];
    for (caso, regras) in casos {
        for guilds in [algumas(9), vec![falsa::new("uma", 9_000, 5_200)]] {
            rodada::new(&guilds, regras.clone()).confere_todas(caso, &guilds);
        }
    }
}

#[test]
fn derruba_so_ela() {
    let guilds = algumas(14);
    let ruins = vec!["g3", "g8"];
    let r = rodada::new(
        &guilds,
        regras {
            derrubam: ruins.clone(),
            ..regras::default()
        },
    );
    for (i, guild) in guilds.iter().enumerate() {
        if ruins.contains(&guild.id.as_str()) {
            assert_eq!(r.fins[i], Some(Err(caiu.into())));
        } else {
            r.confere("ao lado de uma que derruba", i, guild);
        }
    }
    assert!(r.quedas <= 5, "{} quedas", r.quedas);

    let so = [falsa::new("x", 50, 50)];
    let r = rodada::new(
        &so,
        regras {
            derrubam: vec!["x"],
            ..regras::default()
        },
    );
    assert_eq!(r.fins[0], Some(Err(caiu.into())));
    assert!((2..=3).contains(&r.quedas), "{} quedas", r.quedas);
}

#[test]
fn muda() {
    for membros in [200, 5_000] {
        let guilds = [
            falsa::new("a", 3_000, 500),
            falsa::new("muda", membros, 100),
            falsa::new("b", 120, 30),
        ];
        let r = rodada::new(
            &guilds,
            regras {
                mudas: vec!["muda"],
                ..regras::default()
            },
        );
        assert!(r.membros[1].is_empty() && r.fins[1].is_some());
        r.confere("ao lado de uma muda", 0, &guilds[0]);
        r.confere("ao lado de uma muda", 2, &guilds[2]);
        assert!(r.segs < 15.0, "{} s", r.segs);
    }
}

#[test]
fn dono_de_uma_vez() {
    let enorme = [falsa::dona("grande", 25_000, 4_000)];
    let r = rodada::new(&enorme, regras::default());
    r.confere_todas("dono", &enorme);
    assert_eq!((&r.fins[0], r.pedidos), (&Some(Ok("gateway-chunk")), 1));

    let r = rodada::new(
        &enorme,
        regras {
            perdidas: vec![9],
            ..regras::default()
        },
    );
    assert!(r.membros[0].len() >= 24_000 && matches!(r.fins[0], Some(Ok(_))));

    let r = rodada::new(
        &enorme,
        regras {
            recusa: true,
            ..regras::default()
        },
    );
    r.confere_todas("dono, recusado no começo", &enorme);
    assert!((21.5..26.0).contains(&r.segs), "{} s", r.segs);

    let pequena = [falsa::dona("pequena", 400, 60)];
    let r = rodada::new(
        &pequena,
        regras {
            recusa: true,
            ..regras::default()
        },
    );
    r.confere_todas("pequena, recusada no começo", &pequena);
    assert!(r.segs < 2.0, "{} s", r.segs);
}

#[test]
fn parar_fecha() {
    let (eventos, _recebe) = mpsc::channel();
    let alvos = algumas(12).iter().map(falsa::alvo).collect();
    let mut coleta = coleta::new(alvos, sabe::default(), eventos);
    let agora = Instant::now();
    coleta.avanca(agora);
    while coleta.proximo(agora + carona).is_some() {}
    let pedidos = coleta.fecha(agora);
    let fechadas: Vec<&Value> = pedidos
        .iter()
        .flat_map(|pedido| pedido["d"]["subscriptions"].as_object().unwrap().values())
        .collect();
    assert_eq!(fechadas.len(), maxguilds);
    assert!(fechadas.iter().all(|sub| sub["channels"] == json!({})));
}

#[test]
fn sem_canais() {
    let (eventos, recebe) = mpsc::channel();
    let alvo = alvo {
        cega: true,
        canais: Vec::new(),
        ..falsa::new("g", 10, 10).alvo()
    };
    assert!(coleta::new(vec![alvo], sabe::default(), eventos).acabou());
    assert!(matches!(recebe.try_recv(), Ok((0, evento::cega))));
}
