use flate2::{Decompress, DecompressError, FlushDecompress, Status};

const fim: [u8; 4] = [0x00, 0x00, 0xff, 0xff];
const inicio: usize = 16 * 1024;
const minimo: usize = 32 * 1024;
const mais: usize = 64 * 1024;

pub struct zlib {
    fluxo: Decompress,
    resto: Vec<u8>,
}

impl zlib {
    pub fn new() -> Self {
        Self {
            fluxo: Decompress::new(true),
            resto: Vec::new(),
        }
    }

    pub fn junta(&mut self, parte: &[u8]) -> Result<Option<Vec<u8>>, DecompressError> {
        self.resto.extend_from_slice(parte);
        if !self.resto.ends_with(&fim) {
            return Ok(None);
        }
        let msg = std::mem::take(&mut self.resto);
        self.abre(&msg).map(Some)
    }

    fn abre(&mut self, msg: &[u8]) -> Result<Vec<u8>, DecompressError> {
        let mut texto = Vec::with_capacity(msg.len().saturating_mul(8).max(inicio));
        let mut lidos = 0;
        loop {
            if texto.capacity() - texto.len() < minimo {
                texto.reserve(texto.len().max(mais));
            }
            let (entrou, saiu) = (self.fluxo.total_in(), self.fluxo.total_out());
            let status =
                self.fluxo
                    .decompress_vec(&msg[lidos..], &mut texto, FlushDecompress::Sync)?;
            lidos += (self.fluxo.total_in() - entrou) as usize;
            let parado = self.fluxo.total_in() == entrou && self.fluxo.total_out() == saiu;
            let pronto = lidos >= msg.len() && texto.len() < texto.capacity();
            if pronto || parado || status == Status::StreamEnd {
                return Ok(texto);
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use flate2::{Compress, Compression, FlushCompress};
    use serde_json::{json, Value};

    struct ruido {
        n: u64,
    }

    impl ruido {
        fn prox(&mut self) -> u64 {
            self.n = self.n.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let m = (self.n ^ (self.n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let m = (m ^ (m >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            m ^ (m >> 31)
        }
    }

    fn membro(n: u64) -> Value {
        json!({
            "user": {
                "id": n.to_string(),
                "username": format!("u{:x}", n >> 40),
                "avatar": format!("{n:032x}"),
                "global_name": null,
                "discriminator": "0",
                "public_flags": 0
            },
            "nick": null,
            "roles": ["1", "2"],
            "joined_at": "2024-01-02T03:04:05.000000+00:00",
            "premium_since": null,
            "mute": false,
            "deaf": false
        })
    }

    #[test]
    fn fluxo_inteiro() {
        let mut comprime = Compress::new(Compression::new(3), true);
        let mut z = zlib::new();
        let mut ruido = ruido { n: 7 };
        let tamanhos = [20, 100, 1, 300, 1000, 3, 60];
        for (msg, &membros) in tamanhos.iter().cycle().take(210).enumerate() {
            let membros: Vec<Value> = (0..membros).map(|_| membro(ruido.prox())).collect();
            let texto = json!({ "op": 0, "t": "GUILD_MEMBERS_CHUNK", "d": { "members": membros } })
                .to_string();
            let mut cheio = Vec::with_capacity(texto.len() + 1024);
            comprime
                .compress_vec(texto.as_bytes(), &mut cheio, FlushCompress::Sync)
                .unwrap();
            let (a, b) = cheio.split_at(cheio.len() / 2);
            assert_eq!(z.junta(a).unwrap(), None);
            let aberto = z.junta(b).unwrap();
            assert_eq!(aberto.as_deref(), Some(texto.as_bytes()), "mensagem {msg}");
        }
    }
}
