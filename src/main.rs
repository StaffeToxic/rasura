use rasura::solver::{Format, Position, Solver};
use rasura::template::Template;
use rasura::{boleto, conta, date, nfe};
use std::io::BufRead;
use std::process::ExitCode;

const USAGE: &str = "\
uso:
  rasura nfe    \"<44 posições>\" [--cnpj CNPJ] [--modelo 55] [--ate AAMM] [--alfanumerico]
  rasura boleto \"<47 posições>\" [--valor 123,45] [--vencimento AAAA-MM-DD]
  rasura conta  \"<48 posições>\" [--valor 123,45]      água, luz, tributos (começa com 8)

leitura: dígito lido, ? = ilegível, [38] = um destes; espaços, pontos e traços são ignorados
         - lê uma leitura por linha da entrada padrão e responde um JSON por linha
opções:  --corrigir N   admite erros de leitura até o custo N (parecidos custam 1, outros 2; máximo 6)
         --max N        quantas respostas mostrar (padrão 20)
         --json         saída em JSON
saída:   0 resposta única, 1 nenhuma, 2 uso incorreto, 3 ambígua";

#[derive(Default)]
struct Args {
    reading: Option<String>,
    cnpj: Option<String>,
    model: Option<u16>,
    until: Option<u16>,
    letters: bool,
    value: Option<String>,
    due: Option<String>,
    fix: u8,
    max: Option<usize>,
    json: bool,
}

struct Answer {
    count: u128,
    cost: u8,
    codes: Vec<String>,
    positions: Vec<Position>,
}

impl Answer {
    /// The open position whose reading would narrow the answer the most.
    fn look(&self) -> Option<&Position> {
        let open = self.positions.iter().filter(|p| p.options.len() > 1);
        open.min_by(|x, y| x.expected_left().total_cmp(&y.expected_left()))
    }
}

type Fields = Vec<(&'static str, String)>;
type Describe = fn(&str) -> Fields;

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    match run(&argv) {
        Ok(code) => ExitCode::from(code),
        Err(msg) => {
            eprintln!("rasura: {msg}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn run(argv: &[String]) -> Result<u8, String> {
    let (kind, rest) = argv.split_first().ok_or("faltou o comando")?;
    if matches!(kind.as_str(), "-h" | "--help") {
        println!("{USAGE}");
        return Ok(0);
    }
    if matches!(kind.as_str(), "-V" | "--version") {
        println!("rasura {}", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    let args = parse_args(kind, rest)?;
    let reading = args.reading.as_deref().ok_or("faltou a leitura")?;
    if reading == "-" {
        return batch(kind, &args);
    }
    let (answer, describe) = answer(kind, reading, &args)?;
    Ok(report(&answer, &args, describe))
}

/// One JSON object per input line. A bad line is reported and does not stop the others.
fn batch(kind: &str, args: &Args) -> Result<u8, String> {
    let mut all_unique = true;
    for (i, line) in std::io::stdin().lock().lines().enumerate() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let prefix = format!("\"linha\":{},", i + 1);
        match answer(kind, line.trim_start_matches('\u{feff}').trim(), args) {
            Ok((a, describe)) => {
                all_unique &= a.count == 1;
                print_json(&prefix, &a, describe);
            }
            Err(e) => {
                all_unique = false;
                println!("{{{prefix}\"erro\":\"{}\"}}", escape(&e));
            }
        }
    }
    Ok(if all_unique { 0 } else { 3 })
}

fn escape(text: &str) -> String {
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

fn answer(kind: &str, reading: &str, args: &Args) -> Result<(Answer, Describe), String> {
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
            let (y, m, _) = date::civil_from_days(date::today());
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

fn parse_args(kind: &str, rest: &[String]) -> Result<Args, String> {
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

fn report(a: &Answer, args: &Args, describe: Describe) -> u8 {
    let look = a.look();
    if args.json {
        print_json("", a, describe);
    } else {
        let more = if a.count == u128::MAX {
            "pelo menos "
        } else {
            ""
        };
        println!("{more}{} resposta(s) possível(is)", a.count);
        if a.cost > 0 && a.count > 0 {
            println!("supondo erros de leitura de custo {}", a.cost);
        }
        for code in &a.codes {
            println!("\n{code}");
            for (k, v) in describe(code) {
                println!("  {k}: {v}");
            }
        }
        if a.count > a.codes.len() as u128 {
            println!("\n... e mais {}", a.count - a.codes.len() as u128);
        }
        for p in a.positions.iter().filter(|p| p.options.len() == 1) {
            println!(
                "\nposição {}: só pode ser {}",
                p.index + 1,
                p.options[0].0 as char
            );
        }
        if let Some(p) = look {
            println!(
                "\nvale reexaminar a posição {}: conhecê-la deixa cerca de {:.0} resposta(s)",
                p.index + 1,
                p.expected_left()
            );
        }
        if a.count > 0 {
            println!(
                "\nOs dígitos verificadores conferem, mas isso não prova que o documento existe."
            );
        }
    }
    match a.count {
        0 => 1,
        1 => 0,
        _ => 3,
    }
}

/// The described fields hold no quotes, backslashes or control characters, so none needs escaping.
fn print_json(prefix: &str, a: &Answer, describe: Describe) {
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
    println!(
        "{{{prefix}\"total\":\"{}\",\"custo\":{},\"reexaminar\":{},\"respostas\":[{}]}}",
        a.count,
        a.cost,
        a.look()
            .map_or("null".into(), |p| (p.index + 1).to_string()),
        codes.join(",")
    );
}
