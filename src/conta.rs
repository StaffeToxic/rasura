//! Linha digitável of a utility or tax bill (arrecadação): 48 digits, four blocks of 11 + DV.
//! Barcode: 8, segment, value kind, general DV, value (11), company and free digits (29).

use crate::solver::Format;

pub const LEN: usize = 48;

const SEGMENTS: &[(u8, &str)] = &[
    (1, "prefeituras"),
    (2, "saneamento"),
    (3, "energia elétrica e gás"),
    (4, "telecomunicações"),
    (5, "órgãos governamentais"),
    (6, "carnês e assemelhados"),
    (7, "multas de trânsito"),
    (9, "uso exclusivo do banco"),
];

pub struct Conta;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    segment: u8, // held until the third digit tells which modulus applies
    mod11: bool,
    block: u8, // residue of the current block
    whole: u8, // residue of the barcode without its general check digit
    general: u8,
}

fn term(mod11: bool, digit: u8, from_right: usize) -> u8 {
    if mod11 {
        (usize::from(digit) * (2 + from_right % 8) % 11) as u8
    } else {
        let p = digit * if from_right.is_multiple_of(2) { 2 } else { 1 };
        p / 10 + p % 10
    }
}

fn check_digit(mod11: bool, residue: u8) -> u8 {
    match (mod11, residue) {
        (true, 0 | 1) => 0,
        (true, r) => 11 - r,
        (false, r) => (10 - r) % 10,
    }
}

impl State {
    fn absorb(&mut self, barcode_pos: usize, digit: u8) {
        let modulus = if self.mod11 { 11 } else { 10 };
        let in_block = term(self.mod11, digit, 10 - barcode_pos % 11);
        self.block = (self.block + in_block) % modulus;
        if barcode_pos != 3 {
            let from_right = if barcode_pos > 3 { 43 } else { 42 } - barcode_pos;
            self.whole = (self.whole + term(self.mod11, digit, from_right)) % modulus;
        }
    }
}

impl Format for Conta {
    type State = State;
    const LEN: usize = LEN;

    fn start(&self) -> State {
        State {
            segment: 0,
            mod11: false,
            block: 0,
            whole: 0,
            general: 0,
        }
    }

    fn step(&self, pos: usize, sym: u8, mut s: State) -> Option<State> {
        if !sym.is_ascii_digit() {
            return None;
        }
        let v = sym - b'0';
        if pos % 12 == 11 {
            let ok = v == check_digit(s.mod11, s.block);
            return ok.then_some(State { block: 0, ..s });
        }
        let b = pos / 12 * 11 + pos % 12;
        match b {
            0 => return (v == 8).then_some(s),
            1 => {
                s.segment = v;
                return SEGMENTS.iter().any(|x| x.0 == v).then_some(s);
            }
            2 => {
                if !(6..=9).contains(&v) {
                    return None;
                }
                s.mod11 = v >= 8;
                s.absorb(0, 8);
                let segment = std::mem::take(&mut s.segment);
                s.absorb(1, segment);
            }
            3 => s.general = v,
            _ => {}
        }
        s.absorb(b, v);
        Some(s)
    }

    fn accept(&self, s: State) -> bool {
        check_digit(s.mod11, s.whole) == s.general
    }
}

/// Barcode digits (44) behind a complete linha digitável.
pub fn barcode(line: &str) -> String {
    let digits = line.char_indices().filter(|(i, _)| i % 12 != 11);
    digits.map(|(_, c)| c).collect()
}

pub fn describe(line: &str) -> Vec<(&'static str, String)> {
    let code = barcode(line);
    let segment = SEGMENTS
        .iter()
        .find(|s| s.0 + b'0' == code.as_bytes()[1])
        .map_or("?", |s| s.1);
    let mut out = vec![("segmento", segment.to_string())];
    // Kinds 7 and 9 hold a reference quantity instead of an amount in reais.
    if matches!(code.as_bytes()[2], b'6' | b'8') {
        let cents: u64 = code[4..15].parse().unwrap_or(0);
        out.push(("valor", format!("{}.{:02}", cents / 100, cents % 100)));
    }
    out.push(("codigo_de_barras", code));
    out
}
