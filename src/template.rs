//! What could be read from the paper: for each position, the possible symbols and their cost.

/// Pairs of symbols that scanners, thermal paper and tired eyes mix up.
const LOOKALIKES: &[(u8, u8)] = &[
    (b'0', b'6'),
    (b'0', b'8'),
    (b'0', b'9'),
    (b'1', b'4'),
    (b'1', b'7'),
    (b'2', b'7'),
    (b'3', b'8'),
    (b'3', b'5'),
    (b'3', b'9'),
    (b'4', b'9'),
    (b'5', b'6'),
    (b'5', b'8'),
    (b'6', b'8'),
    (b'8', b'9'),
];

const DIGITS: &[u8] = b"0123456789";

#[derive(Debug, Clone)]
pub struct Template(Vec<Vec<(u8, u8)>>);

impl Template {
    /// Parses a reading. `letters` tells whether an unknown position may be a letter.
    pub fn parse(text: &str, len: usize, letters: impl Fn(usize) -> bool) -> Result<Self, String> {
        let mut out: Vec<Vec<(u8, u8)>> = Vec::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            match c {
                ' ' | '.' | '-' | '/' => {}
                '?' => {
                    let mut all = DIGITS.to_vec();
                    if letters(out.len()) {
                        all.extend(b'A'..=b'Z');
                    }
                    out.push(all.into_iter().map(|s| (s, 0)).collect());
                }
                '[' => {
                    let mut set = Vec::new();
                    loop {
                        match chars.next() {
                            Some(']') => break,
                            Some(c) if c.is_ascii_alphanumeric() => {
                                set.push((c.to_ascii_uppercase() as u8, 0))
                            }
                            _ => return Err("conjunto inválido: use, por exemplo, [38]".into()),
                        }
                    }
                    set.sort_unstable();
                    set.dedup();
                    if set.is_empty() {
                        return Err("conjunto [] vazio".into());
                    }
                    out.push(set);
                }
                c if c.is_ascii_alphanumeric() => out.push(vec![(c.to_ascii_uppercase() as u8, 0)]),
                c => return Err(format!("caractere inesperado: {c:?}")),
            }
        }
        if out.len() != len {
            return Err(format!(
                "a leitura tem {} posições, o esperado são {len}",
                out.len()
            ));
        }
        Ok(Template(out))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn at(&self, pos: usize) -> &[(u8, u8)] {
        &self.0[pos]
    }

    /// Accepts misreadings: a lookalike digit costs 1 and any other digit costs 2.
    /// Positions already open are left alone.
    pub fn allow_errors(&mut self) {
        for options in &mut self.0 {
            let &[(read, 0)] = options.as_slice() else {
                continue;
            };
            for &d in DIGITS {
                if d != read {
                    let alike = LOOKALIKES.contains(&(d.min(read), d.max(read)));
                    options.push((d, if alike { 1 } else { 2 }));
                }
            }
        }
    }

    /// Imposes symbols known from another source, starting at `start`.
    pub fn pin(&mut self, start: usize, known: &str, what: &str) -> Result<(), String> {
        for (i, sym) in known.bytes().enumerate() {
            let options = &mut self.0[start + i];
            if !options.iter().any(|o| o.0 == sym) {
                return Err(format!(
                    "{what} exige '{}' na posição {}, mas a leitura diz outra coisa",
                    sym as char,
                    start + i + 1
                ));
            }
            *options = vec![(sym, 0)];
        }
        Ok(())
    }
}
