use rasura::app::{Answer, Args, Describe, answer, escape, json, parse_args};
use rasura::date;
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
    let mut args = parse_args(kind, rest)?;
    args.today = date::today();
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
                println!("{}", json(&prefix, &a, describe));
            }
            Err(e) => {
                all_unique = false;
                println!("{{{prefix}\"erro\":\"{}\"}}", escape(&e));
            }
        }
    }
    Ok(if all_unique { 0 } else { 3 })
}

fn report(a: &Answer, args: &Args, describe: Describe) -> u8 {
    let look = a.look();
    if args.json {
        println!("{}", json("", a, describe));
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
