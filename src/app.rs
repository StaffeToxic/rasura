//! What the command line and the web page have in common: options in, answer out.

use crate::solver::{Format, Position, Solver};
use crate::template::Template;
use crate::{boleto, conta, date, nfe};

#[derive(Default)]
pub struct Args {
    pub reading: Option<String>,
    pub cnpj: Option<String>,
    pub model: Option<u16>,
    pub until: Option<u16>,
    pub letters: bool,
    pub value: Option<String>,
    pub due: Option<String>,
    pub fix: u8,
    pub max: Option<usize>,
    pub json: bool,
    /// Days since 1970-01-01. The caller gives it because a browser module has no system clock.
    pub today: i64,
}

pub struct Answer {
    pub count: u128,
    pub cost: u8,
    pub codes: Vec<String>,
    pub positions: Vec<Position>,
}

impl Answer {
    /// The open position whose reading would narrow the answer the most.
    pub fn look(&self) -> Option<&Position> {
        let open = self.positions.iter().filter(|p| p.options.len() > 1);
        open.min_by(|x, y| x.expected_left().total_cmp(&y.expected_left()))
    }
}

pub type Fields = Vec<(&'static str, String)>;
pub type Describe = fn(&str) -> Fields;

pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn answer(kind: &str, reading: &str, args: &Args) -> Result<(Answer, Describe), String> {
    let (len, letters) = match kind {
        "nfe" => (nfe::LEN, args.letters),
        "boleto" => (boleto::LEN, false),
        _ => (conta::LEN, false),
    };
    let mut t = Template::parse(reading, len, |p| letters && nfe::may_be_letter(p))?;
    if args.fix > 0 {
        t.allow_errors();
    }
    let value = match &args.value {
        Some(v) => Some(boleto::parse_value(v).ok_or("--valor inválido: use 1234,56")?),
        None => None,
    };
    match kind {
        "nfe" => {
            if let Some(c) = &args.cnpj {
                let c: String = c.chars().filter(|c| !"./- ".contains(*c)).collect();
                if c.len() != 14 || !c.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    return Err("--cnpj precisa de 14 caracteres".into());
                }
                t.pin(nfe::CNPJ_AT, &c.to_ascii_uppercase(), "--cnpj")?;
            }
            let (y, m, _) = date::civil_from_days(args.today);
            let format = nfe::Nfe {
                until: args.until.unwrap_or(((y % 100) * 100 + m) as u16),
                models: args.model.map_or(nfe::DEFAULT_MODELS.to_vec(), |m| vec![m]),
            };
            Ok((solve(&format, &t, args), nfe::describe))
        }
        "boleto" => {
            if let Some(v) = value {
                t.pin(boleto::VALUE_AT, &v, "--valor")?;
            }
            if let Some(d) = &args.due {
                let f = date::parse(d).and_then(boleto::factor);
                let f = f.ok_or("--vencimento inválido: use AAAA-MM-DD, a partir de 2000-07-03")?;
                t.pin(boleto::FACTOR_AT, &f, "--vencimento")?;
            }
            Ok((solve(&boleto::Boleto, &t, args), boleto::describe))
        }
        _ => {
            if let Some(v) = value {
                // The eleven digits of the value straddle the first block's check digit.
                let v = format!("0{v}");
                t.pin(4, &v[..7], "--valor")?;
                t.pin(12, &v[7..], "--valor")?;
            }
            Ok((solve(&conta::Conta, &t, args), conta::describe))
        }
    }
}

pub fn parse_args(kind: &str, rest: &[String]) -> Result<Args, String> {
    if !matches!(kind, "nfe" | "boleto" | "conta") {
        return Err(format!("comando desconhecido: {kind}"));
    }
    let nfe = kind == "nfe";
    let mut a = Args::default();
    let mut it = rest.iter();
    while let Some(arg) = it.next() {
        let mut next = || it.next().ok_or(format!("{arg} precisa de um valor"));
        let bad = |_| format!("valor inválido para {arg}");
        match arg.as_str() {
            "--json" => a.json = true,
            "--max" => a.max = Some(next()?.parse().map_err(bad)?),
            "--corrigir" => {
                a.fix = next()?.parse().map_err(bad)?;
                if a.fix > 6 {
                    return Err("--corrigir aceita no máximo 6".into());
                }
            }
            "--alfanumerico" if nfe => a.letters = true,
            "--cnpj" if nfe => a.cnpj = Some(next()?.clone()),
            "--modelo" if nfe => a.model = Some(next()?.parse().map_err(bad)?),
            "--ate" if nfe => a.until = Some(next()?.parse().map_err(bad)?),
            "--valor" if !nfe => a.value = Some(next()?.clone()),
            "--vencimento" if kind == "boleto" => a.due = Some(next()?.clone()),
            s if s.starts_with("--") => return Err(format!("opção desconhecida para {kind}: {s}")),
            _ if a.reading.is_none() => a.reading = Some(arg.clone()),
            _ => return Err("a leitura deve vir entre aspas, em um só argumento".into()),
        }
    }
    Ok(a)
}

/// Stops at the lowest cost that has an answer: fewer misreadings are the better explanation.
fn solve<F: Format>(format: &F, template: &Template, args: &Args) -> Answer {
    let mut solver = Solver::new(format, template);
    let cost = (0..=args.fix)
        .find(|&c| solver.count(c) > 0)
        .unwrap_or(args.fix);
    Answer {
        count: solver.count(cost),
        cost,
        codes: solver.list(cost, args.max.unwrap_or(20)),
        positions: if cost == 0 {
            solver.positions()
        } else {
            Vec::new()
        },
    }
}

/// The described fields hold no quotes, backslashes or control characters, so none needs escaping.
pub fn json(prefix: &str, a: &Answer, describe: Describe) -> String {
    let codes: Vec<String> = a
        .codes
        .iter()
        .map(|c| {
            let fields: String = describe(c)
                .iter()
                .map(|(k, v)| format!(",\"{k}\":\"{v}\""))
                .collect();
            format!("{{\"codigo\":\"{c}\"{fields}}}")
        })
        .collect();
    // The count is a string because it may not fit in a JSON number.
    format!(
        "{{{prefix}\"total\":\"{}\",\"custo\":{},\"reexaminar\":{},\"respostas\":[{}]}}",
        a.count,
        a.cost,
        a.look()
            .map_or("null".into(), |p| (p.index + 1).to_string()),
        codes.join(",")
    )
}
