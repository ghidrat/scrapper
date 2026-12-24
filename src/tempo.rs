use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const dia: i64 = segdia * 1_000;

const segdia: i64 = 86_400;
const diasera: i64 = 146_097;
const anosera: i64 = 400;
const epoca: i64 = 719_468;

pub fn segs() -> u64 {
    desde().as_secs()
}

pub fn agora() -> i64 {
    desde().as_millis() as i64
}

pub fn ms(texto: &str) -> Option<i64> {
    let texto = texto.trim();
    let b = texto.as_bytes();
    let ok = b.len() >= 19
        && b[4] == b'-'
        && b[7] == b'-'
        && matches!(b[10], b'T' | b' ')
        && b[13] == b':'
        && b[16] == b':';
    if !ok {
        return None;
    }
    let num = |de: usize, ate: usize| texto.get(de..ate)?.parse::<i64>().ok();
    let dias = dias(num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let segs = num(11, 13)? * 3600 + num(14, 16)? * 60 + num(17, 19)?;
    let fuso = fuso(&texto[19..]);
    Some((dias * segdia + segs - fuso) * 1000)
}

pub fn iso(ms: i64) -> String {
    let segs = ms.div_euclid(1000);
    let (ano, mes, d) = data(segs.div_euclid(segdia));
    let resto = segs.rem_euclid(segdia);
    let (hora, min, seg) = (resto / 3600, resto % 3600 / 60, resto % 60);
    format!("{ano:04}-{mes:02}-{d:02}T{hora:02}:{min:02}:{seg:02}.000000+00:00")
}

fn desde() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn fuso(resto: &str) -> i64 {
    let Some(i) = resto.find(['+', '-']) else {
        return 0;
    };
    let fuso = &resto[i..];
    let num = |de: usize, ate: usize| {
        fuso.get(de..ate)
            .and_then(|t| t.parse::<i64>().ok())
            .unwrap_or(0)
    };
    let segs = num(1, 3) * 3600 + num(4, 6) * 60;
    if fuso.starts_with('-') {
        -segs
    } else {
        segs
    }
}

fn dias(ano: i64, mes: i64, d: i64) -> i64 {
    let a = if mes <= 2 { ano - 1 } else { ano };
    let m = if mes > 2 { mes - 3 } else { mes + 9 };
    let era = a.div_euclid(anosera);
    let anoera = a.rem_euclid(anosera);
    let diaano = (153 * m + 2) / 5 + d - 1;
    let diaera = anoera * 365 + anoera / 4 - anoera / 100 + diaano;
    era * diasera + diaera - epoca
}

fn data(dias: i64) -> (i64, i64, i64) {
    let dias = dias + epoca;
    let era = dias.div_euclid(diasera);
    let diaera = dias.rem_euclid(diasera);
    let anoera = (diaera - diaera / 1460 + diaera / 36_524 - diaera / 146_096) / 365;
    let diaano = diaera - (365 * anoera + anoera / 4 - anoera / 100);
    let m = (5 * diaano + 2) / 153;
    let d = diaano - (153 * m + 2) / 5 + 1;
    let mes = if m < 10 { m + 3 } else { m - 9 };
    let ano = era * anosera + anoera + i64::from(mes <= 2);
    (ano, mes, d)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_iso() {
        assert_eq!(ms("1970-01-01T00:00:00+00:00"), Some(0));
        assert_eq!(
            ms("2024-03-12T18:22:10.123000+00:00"),
            Some(1_710_267_730_000)
        );
        assert_eq!(ms("2024-03-12T15:22:10-03:00"), Some(1_710_267_730_000));
        assert_eq!(ms("invalid"), None);
    }

    #[test]
    fn ida_volta() {
        for t in [0, 951_782_400_000, 1_710_267_730_000, 1_800_000_000_000] {
            assert_eq!(ms(&iso(t)), Some(t));
        }
    }
}
