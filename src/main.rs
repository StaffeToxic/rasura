use rasura::solver::{Format, Position, Solver};
use rasura::template::Template;
use rasura::{boleto, date, nfe};
use std::process::ExitCode;

const USAGE: &str = "\
uso:
  rasura nfe    \"<44 posições>\" [--cnpj CNPJ] [--modelo 55] [--ate AAMM] [--alfanumerico]
  rasura boleto \"<47 posições>\" [--valor 123,45] [--vencimento AAAA-MM-DD]

leitura: dígito lido, ? = ilegível, [38] = um destes; espaços, pontos e traços são ignorados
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

type Fields = Vec<(&'static str, String)>;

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
    let args = parse_args(kind, rest)?;
    let reading = args.reading.as_deref().ok_or("faltou a leitura")?;
    match kind.as_str() {
        "nfe" => {
            let mut t =
                Template::parse(reading, nfe::LEN, |p| args.letters && nfe::may_be_letter(p))?;
            if args.fix > 0 {
                t.allow_errors();
            }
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
            Ok(report(&solve(&format, &t, &args), &args, nfe::describe))
        }
        _ => {
            let mut t = Template::parse(reading, boleto::LEN, |_| false)?;
            if args.fix > 0 {
                t.allow_errors();
            }
            if let Some(v) = &args.value {
                let v = boleto::parse_value(v).ok_or("--valor inválido: use 1234,56")?;
                t.pin(boleto::VALUE_AT, &v, "--valor")?;
            }
            if let Some(d) = &args.due {
                let f = date::parse(d).and_then(boleto::factor);
                let f = f.ok_or("--vencimento inválido: use AAAA-MM-DD, a partir de 2000-07-03")?;
                t.pin(boleto::FACTOR_AT, &f, "--vencimento")?;
            }
            Ok(report(
                &solve(&boleto::Boleto, &t, &args),
                &args,
                boleto::describe,
            ))
        }
    }
}

fn parse_args(kind: &str, rest: &[String]) -> Result<Args, String> {
    if !matches!(kind, "nfe" | "boleto") {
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
            "--vencimento" if !nfe => a.due = Some(next()?.clone()),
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

fn report(a: &Answer, args: &Args, describe: fn(&str) -> Fields) -> u8 {
    let mut open: Vec<&Position> = a.positions.iter().filter(|p| p.options.len() > 1).collect();
    open.sort_by(|x, y| x.expected_left().total_cmp(&y.expected_left()));
    let look = open.first();
    if args.json {
        print_json(a, look.map(|p| p.index + 1), describe);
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

/// Every string printed here is made of ASCII letters, digits and punctuation, so none needs escaping.
fn print_json(a: &Answer, look: Option<usize>, describe: fn(&str) -> Fields) {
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
        "{{\"total\":\"{}\",\"custo\":{},\"reexaminar\":{},\"respostas\":[{}]}}",
        a.count,
        a.cost,
        look.map_or("null".into(), |p| p.to_string()),
        codes.join(",")
    );
}
