//! Linha digitável of a bank boleto: 47 digits.
//! Field 1 (9 + DV), field 2 (10 + DV), field 3 (10 + DV), general DV, due factor (4), value (10).

use crate::date::{days_from_civil, iso};
use crate::solver::Format;

pub const LEN: usize = 47;
pub const FACTOR_AT: usize = 33;
pub const VALUE_AT: usize = 37;

pub struct Boleto;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    m10: u8,
    m11: u8,
    general: u8, // general check digit, read before the digits it also covers
    factor: u16,
}

/// Position in the 44-digit barcode, or `None` for the check digits of fields 1 to 3.
fn barcode_pos(pos: usize) -> Option<usize> {
    match pos {
        0..=3 => Some(pos),
        4..=8 => Some(pos + 15),
        10..=19 => Some(pos + 14),
        21..=30 => Some(pos + 13),
        32 => Some(4),
        33..=46 => Some(pos - 28),
        _ => None,
    }
}

impl Format for Boleto {
    type State = State;
    const LEN: usize = LEN;

    fn start(&self) -> State {
        State {
            m10: 0,
            m11: 0,
            general: 0,
            factor: 0,
        }
    }

    fn step(&self, pos: usize, sym: u8, mut s: State) -> Option<State> {
        if !sym.is_ascii_digit() {
            return None;
        }
        let v = sym - b'0';
        let first = match pos {
            0..=9 => 0,
            10..=20 => 9, // fields 2 and 3 have an even length, so their weights start at 1
            21..=31 => 20,
            _ => pos,
        };
        match barcode_pos(pos) {
            None => {
                return (v == (10 - s.m10) % 10).then_some(State { m10: 0, ..s });
            }
            Some(4) => {
                s.general = v;
                return (v != 0).then_some(s);
            }
            Some(b) => {
                let from_right = if b > 4 { 43 - b } else { 42 - b };
                let weight = 2 + from_right as u32 % 8;
                s.m11 = ((u32::from(s.m11) + u32::from(v) * weight) % 11) as u8;
            }
        }
        if pos < 32 {
            let p = if (pos - first).is_multiple_of(2) {
                v * 2
            } else {
                v
            };
            s.m10 = (s.m10 + p / 10 + p % 10) % 10;
        }
        if pos == 3 && v != 9 {
            return None; // currency: 9 is the real
        }
        if (33..=36).contains(&pos) {
            s.factor = s.factor * 10 + u16::from(v);
            if pos == 36 {
                let f = std::mem::take(&mut s.factor);
                if f != 0 && f < 1000 {
                    return None;
                }
            }
        }
        Some(s)
    }

    fn accept(&self, s: State) -> bool {
        let dv = match 11 - s.m11 {
            10 | 11 => 1,
            d => d,
        };
        dv == s.general
    }
}

/// Barcode digits (44) behind a complete linha digitável.
pub fn barcode(line: &str) -> String {
    let mut out = vec![b'0'; 44];
    for (i, d) in line.bytes().enumerate() {
        if let Some(b) = barcode_pos(i) {
            out[b] = d;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn epoch() -> i64 {
    days_from_civil(1997, 10, 7)
}

/// Due factor of a date. It went from 9999 on 2025-02-21 back to 1000 on the next day.
pub fn factor(due: i64) -> Option<String> {
    let f = due - epoch();
    let f = if f > 9999 { f - 9000 } else { f };
    (1000..=9999).contains(&f).then(|| format!("{f:04}"))
}

/// Value in centavos from text such as `1234.56` or `1234,56`.
pub fn parse_value(text: &str) -> Option<String> {
    let (reais, cents) = text.split_once(['.', ',']).unwrap_or((text, "00"));
    let digits = format!("{reais}{cents}");
    let valid = cents.len() == 2 && !reais.is_empty() && digits.len() <= 10;
    (valid && digits.bytes().all(|b| b.is_ascii_digit())).then(|| format!("{digits:0>10}"))
}

pub fn describe(line: &str) -> Vec<(&'static str, String)> {
    let f: i64 = line[33..37].parse().unwrap_or(0);
    let cents: u64 = line[37..].parse().unwrap_or(0);
    let due = if f == 0 {
        "sem vencimento".to_string()
    } else {
        // The factor alone does not tell the cycle, so both dates are shown.
        format!("{} ou {}", iso(epoch() + f), iso(epoch() + f + 9000))
    };
    vec![
        ("banco", line[..3].to_string()),
        ("vencimento", due),
        ("valor", format!("{}.{:02}", cents / 100, cents % 100)),
        ("codigo_de_barras", barcode(line)),
    ]
}
