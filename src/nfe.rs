//! Access key of NF-e and sibling documents: 44 positions.
//! cUF(2) AAMM(4) CNPJ(14) mod(2) serie(3) nNF(9) tpEmis(1) cNF(8) cDV(1)

use crate::solver::Format;

pub const LEN: usize = 44;
pub const CNPJ_AT: usize = 6;
pub const DEFAULT_MODELS: &[u16] = &[55, 57, 58, 65, 67];

const STATES: &[(u16, &str)] = &[
    (11, "RO"),
    (12, "AC"),
    (13, "AM"),
    (14, "RR"),
    (15, "PA"),
    (16, "AP"),
    (17, "TO"),
    (21, "MA"),
    (22, "PI"),
    (23, "CE"),
    (24, "RN"),
    (25, "PB"),
    (26, "PE"),
    (27, "AL"),
    (28, "SE"),
    (29, "BA"),
    (31, "MG"),
    (32, "ES"),
    (33, "RJ"),
    (35, "SP"),
    (41, "PR"),
    (42, "SC"),
    (43, "RS"),
    (50, "MS"),
    (51, "MT"),
    (52, "GO"),
    (53, "DF"),
];

/// Oldest month accepted: electronic invoices started in 2005.
const FIRST_MONTH: u16 = 501;
/// Before layout 2.0 the position of tpEmis belonged to a nine-digit cNF and could be zero.
const TP_EMIS_SINCE: u16 = 1104;
/// First month in which the emitter's CNPJ may have letters (Nota Técnica Conjunta 2025.001).
const LETTERS_SINCE: u16 = 2607;

const CNPJ_W1: [u32; 13] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2, 0];
const CNPJ_W2: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

pub struct Nfe {
    /// Latest month accepted, as AAMM.
    pub until: u16,
    pub models: Vec<u16>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    field: u16, // value of the field being read, cleared at its end
    key: u8,    // residue of the key's own check digit
    c1: u8,     // residues of the CNPJ check digits
    c2: u8,
    nonzero: bool, // the current CNPJ base or nNF has a digit other than zero
    legacy: bool,
    letters: bool, // the month allows letters in the CNPJ, cleared after its base
}

/// CNPJ base positions accept letters since the alphanumeric CNPJ.
pub fn may_be_letter(pos: usize) -> bool {
    (CNPJ_AT..CNPJ_AT + 12).contains(&pos)
}

fn value(sym: u8) -> u32 {
    u32::from(sym - b'0') // letters follow the same ASCII-48 rule
}

fn check_digit(residue: u8) -> u32 {
    if residue < 2 {
        0
    } else {
        11 - u32::from(residue)
    }
}

fn add(residue: u8, v: u32, weight: u32) -> u8 {
    ((u32::from(residue) + v * weight) % 11) as u8
}

impl Format for Nfe {
    type State = State;
    const LEN: usize = LEN;

    fn start(&self) -> State {
        State {
            field: 0,
            key: 0,
            c1: 0,
            c2: 0,
            nonzero: false,
            legacy: false,
            letters: false,
        }
    }

    fn step(&self, pos: usize, sym: u8, mut s: State) -> Option<State> {
        if !sym.is_ascii_digit() && !(sym.is_ascii_uppercase() && may_be_letter(pos)) {
            return None;
        }
        let v = value(sym);
        if pos == 43 {
            return (v == check_digit(s.key)).then_some(s);
        }
        s.key = add(s.key, v, 2 + (42 - pos as u32) % 8);
        let ok = match pos {
            0..=5 | 20..=21 => {
                s.field = s.field * 10 + v as u16;
                match pos {
                    1 => {
                        let uf = std::mem::take(&mut s.field);
                        STATES.iter().any(|u| u.0 == uf)
                    }
                    4 => v <= 1,
                    5 => {
                        let aamm = std::mem::take(&mut s.field);
                        s.legacy = aamm < TP_EMIS_SINCE;
                        s.letters = aamm >= LETTERS_SINCE;
                        (1..=12).contains(&(aamm % 100))
                            && (FIRST_MONTH..=self.until).contains(&aamm)
                    }
                    21 => self.models.contains(&std::mem::take(&mut s.field)),
                    _ => true,
                }
            }
            6..=19 => {
                let i = pos - CNPJ_AT;
                if v > 9 && !s.letters {
                    return None;
                }
                let ok = match i {
                    12 => s.nonzero && v == check_digit(s.c1),
                    13 => v == check_digit(s.c2),
                    _ => true,
                };
                if i < 13 {
                    s.nonzero |= v != 0;
                    s.c1 = add(s.c1, v, CNPJ_W1[i]);
                    s.c2 = add(s.c2, v, CNPJ_W2[i]);
                    if i == 12 {
                        s.c1 = 0;
                        s.letters = false;
                    }
                } else {
                    s.c2 = 0;
                    s.nonzero = false;
                }
                ok
            }
            25..=33 => {
                s.nonzero |= v != 0;
                pos < 33 || std::mem::take(&mut s.nonzero)
            }
            34 => v != 0 || std::mem::take(&mut s.legacy),
            _ => true,
        };
        if pos == 34 {
            s.legacy = false;
        }
        ok.then_some(s)
    }

    fn accept(&self, _: State) -> bool {
        true
    }
}

pub fn describe(key: &str) -> Vec<(&'static str, String)> {
    let uf = key[0..2].parse::<u16>().unwrap_or(0);
    let name = STATES.iter().find(|u| u.0 == uf).map_or("?", |u| u.1);
    let c = &key[6..20];
    vec![
        ("uf", name.to_string()),
        ("emissao", format!("20{}-{}", &key[2..4], &key[4..6])),
        (
            "cnpj",
            format!(
                "{}.{}.{}/{}-{}",
                &c[..2],
                &c[2..5],
                &c[5..8],
                &c[8..12],
                &c[12..]
            ),
        ),
        ("modelo", key[20..22].to_string()),
        ("serie", key[22..25].to_string()),
        ("numero", key[25..34].to_string()),
    ]
}
