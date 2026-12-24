use rasura::boleto::{self, Boleto};
use rasura::conta::{self, Conta};
use rasura::date;
use rasura::nfe::{self, Nfe};
use rasura::solver::{Format, Solver};
use rasura::template::Template;

// Sample from the NF-e taxpayer manual (layout 1.0) and the widely published Banco do Brasil sample.
const KEY: &str = "52060433009911002506550120000007800267301615";
const LINE: &str = "00190500954014481606906809350314337370000000100";

fn format() -> Nfe {
    Nfe {
        until: 2612,
        models: nfe::DEFAULT_MODELS.to_vec(),
    }
}

fn key_template(s: &str) -> Template {
    Template::parse(s, nfe::LEN, |_| false).unwrap()
}

fn line_template(s: &str) -> Template {
    Template::parse(s, boleto::LEN, |_| false).unwrap()
}

fn erase(code: &str, at: &[usize]) -> String {
    let hidden = |i: usize, c: char| if at.contains(&i) { '?' } else { c };
    code.chars()
        .enumerate()
        .map(|(i, c)| hidden(i, c))
        .collect()
}

/// Independent check, written from the rules and sharing no code with the solver.
fn mod11(digits: &[u32]) -> u32 {
    let weights = (2..=9).cycle();
    digits
        .iter()
        .rev()
        .zip(weights)
        .map(|(d, w)| d * w)
        .sum::<u32>()
        % 11
}

fn key_is_valid(key: &str) -> bool {
    let d: Vec<u32> = key.bytes().map(|b| u32::from(b) - 48).collect();
    let dv = |digits: &[u32]| match mod11(digits) {
        0 | 1 => 0,
        r => 11 - r,
    };
    let month = d[4] * 10 + d[5];
    dv(&d[..43]) == d[43]
        && dv(&d[6..18]) == d[18]
        && dv(&d[6..19]) == d[19]
        && (1..=12).contains(&month)
}

fn line_is_valid(line: &str) -> bool {
    let d: Vec<u32> = line.bytes().map(|b| u32::from(b) - 48).collect();
    let mod10 = |f: &[u32]| {
        let sum: u32 = f
            .iter()
            .rev()
            .zip([2, 1].into_iter().cycle())
            .map(|(d, w)| d * w / 10 + d * w % 10)
            .sum();
        (10 - sum % 10) % 10
    };
    let b: Vec<u32> = boleto::barcode(line)
        .bytes()
        .map(|b| u32::from(b) - 48)
        .collect();
    let rest = [&b[..4], &b[5..]].concat();
    let general = match 11 - mod11(&rest) {
        10 | 11 => 1,
        x => x,
    };
    mod10(&d[..9]) == d[9]
        && mod10(&d[10..20]) == d[20]
        && mod10(&d[21..31]) == d[31]
        && general == b[4]
        && d[3] == 9
}

/// Counts by trying every combination of the erased positions.
fn brute_force(code: &str, at: &[usize], valid: fn(&str) -> bool) -> u128 {
    (0..10usize.pow(at.len() as u32))
        .filter(|&n| {
            let mut c = code.as_bytes().to_vec();
            let mut n = n;
            for &p in at {
                c[p] = b'0' + (n % 10) as u8;
                n /= 10;
            }
            valid(std::str::from_utf8(&c).unwrap())
        })
        .count() as u128
}

fn check<F: Format>(f: &F, t: &Template, code: &str, at: &[usize], valid: fn(&str) -> bool) {
    let mut s = Solver::new(f, t);
    let count = s.count(0);
    assert_eq!(count, brute_force(code, at, valid), "{at:?}");
    let all = s.list(0, 1_000_000);
    assert_eq!(all.len() as u128, count);
    assert!(all.iter().all(|c| valid(c)));
    assert!(all.iter().any(|c| c == code));
    for p in s.positions() {
        assert_eq!(p.options.iter().map(|o| o.1).sum::<u128>(), count);
        for (sym, n) in p.options {
            let having = all.iter().filter(|c| c.as_bytes()[p.index] == sym);
            assert_eq!(having.count() as u128, n);
        }
    }
}

#[test]
fn known_samples_are_valid() {
    assert!(key_is_valid(KEY) && line_is_valid(LINE));
    assert_eq!(Solver::new(&format(), &key_template(KEY)).count(0), 1);
    assert_eq!(Solver::new(&Boleto, &line_template(LINE)).count(0), 1);
}

#[test]
fn key_counts_match_brute_force() {
    // Positions whose field rules (UF, model, nNF, tpEmis) are not in the independent check stay read.
    let sets: [&[usize]; 5] = [
        &[43],
        &[6, 18, 19],
        &[8, 11, 14, 17],
        &[5, 9, 26, 38, 43],
        &[36, 37, 38, 39, 40],
    ];
    for at in sets {
        check(
            &format(),
            &key_template(&erase(KEY, at)),
            KEY,
            at,
            key_is_valid,
        );
    }
}

#[test]
fn boleto_counts_match_brute_force() {
    let sets: [&[usize]; 5] = [
        &[9],
        &[0, 32],
        &[4, 9, 15, 20],
        &[12, 25, 31, 32, 40],
        &[41, 42, 43, 44, 45],
    ];
    for at in sets {
        check(
            &Boleto,
            &line_template(&erase(LINE, at)),
            LINE,
            at,
            line_is_valid,
        );
    }
}

#[test]
fn field_rules_are_enforced() {
    let count = |s: &str| Solver::new(&format(), &key_template(s)).count(0);
    let with = |at: usize, new: &str| format!("{}{new}{}?", &KEY[..at], &KEY[at + new.len()..43]);
    assert_eq!(count(&with(0, "52")), 1);
    assert_eq!(count(&with(0, "10")), 0, "unknown UF");
    assert_eq!(count(&with(4, "13")), 0, "month 13");
    assert_eq!(count(&with(2, "2701")), 0, "after the limit");
    assert_eq!(count(&with(20, "56")), 0, "unknown model");
    assert_eq!(count(&with(25, "000000000")), 0, "nNF zero");
    assert_eq!(count(&with(2, "2601")), 0, "tpEmis zero in a current key");
}

#[test]
fn alphanumeric_cnpj_from_receita_example() {
    // 12.ABC.345/01DE-35 is the example published by Receita Federal.
    let s = "35260812ABC34501DE??550010000000011123456780".to_string();
    let s = format!("{}?", &s[..43]);
    let got = Solver::new(&format(), &key_template(&s)).list(0, 10);
    assert_eq!(got.len(), 1);
    assert_eq!(&got[0][6..20], "12ABC34501DE35");
    assert!(key_is_valid(&got[0]));
}

#[test]
fn misreading_is_corrected_at_the_lowest_cost() {
    let wrong = KEY.replacen("3009911", "8009911", 1); // 3 read as 8
    let mut t = key_template(&wrong);
    assert_eq!(Solver::new(&format(), &t).count(0), 0);
    t.allow_errors();
    let format = format();
    let mut s = Solver::new(&format, &t);
    assert_eq!(s.count(0), 0);
    assert!(s.list(1, 100).contains(&KEY.to_string()));
}

#[test]
fn fully_erased_code_saturates_or_counts_quickly() {
    assert!(Solver::new(&format(), &key_template(&"?".repeat(44))).count(0) > 1u128 << 100);
    assert!(Solver::new(&Boleto, &line_template(&"?".repeat(47))).count(0) > 1u128 << 100);
}

#[test]
fn due_factor_restarts_in_2025() {
    let f = |s| boleto::factor(date::parse(s).unwrap());
    assert_eq!(f("2000-07-03").as_deref(), Some("1000"));
    assert_eq!(f("2025-02-21").as_deref(), Some("9999"));
    assert_eq!(f("2025-02-22").as_deref(), Some("1000"));
    assert_eq!(f("2000-07-02"), None);
    assert_eq!(date::parse("2025-02-29"), None);
}

#[test]
fn bad_input_is_rejected() {
    let parse = |s: &str| Template::parse(s, 3, |_| false);
    for bad in ["12", "1234", "12[", "12[]", "12é", "1[2?]3"] {
        assert!(parse(bad).is_err(), "{bad}");
    }
    let mut t = parse("1.?[38]").unwrap();
    assert!(t.pin(0, "2", "x").is_err());
    assert!(t.pin(1, "73", "x").is_ok());
    assert_eq!(boleto::parse_value("1,00").as_deref(), Some("0000000100"));
    assert_eq!(boleto::parse_value("1,5"), None);
}

/// Check digit of a bill, written from the rules and sharing no code with the solver.
fn bill_dv(digits: &[u32], mod_11: bool) -> u32 {
    if mod_11 {
        return match mod11(digits) {
            0 | 1 => 0,
            r => 11 - r,
        };
    }
    let weights = [2, 1].into_iter().cycle();
    let terms = digits.iter().rev().zip(weights).map(|(d, w)| d * w);
    (10 - terms.map(|p| p / 10 + p % 10).sum::<u32>() % 10) % 10
}

fn bill_is_valid(line: &str) -> bool {
    let d: Vec<u32> = line.bytes().map(|b| u32::from(b) - 48).collect();
    let mod_11 = d[2] >= 8;
    let code: Vec<u32> = d.chunks(12).flat_map(|b| b[..11].to_vec()).collect();
    let rest = [&code[..3], &code[4..]].concat();
    d.chunks(12).all(|b| bill_dv(&b[..11], mod_11) == b[11]) && bill_dv(&rest, mod_11) == code[3]
}

/// Builds a valid line from 43 barcode digits, given without the general check digit.
fn bill(code: &str) -> String {
    let mut d: Vec<u32> = code.bytes().map(|b| u32::from(b) - 48).collect();
    let mod_11 = d[2] >= 8;
    d.insert(3, bill_dv(&d, mod_11));
    let block = |b: &[u32]| [b, &[bill_dv(b, mod_11)]].concat();
    let line: Vec<u32> = d.chunks(11).flat_map(block).collect();
    line.iter().map(u32::to_string).collect()
}

#[test]
fn bill_counts_match_brute_force() {
    let sample = [0, 1, 2, 3, 0, 0, 6, 7, 8, 9, 6]; // worked example of the FEBRABAN layout
    assert_eq!((bill_dv(&sample, false), bill_dv(&sample, true)), (3, 0));
    let tail = "0000001234500123456789012345678901234567"; // value 123.45, then free digits
    for head in ["836", "848"] {
        let line = bill(&format!("{head}{tail}"));
        assert!(bill_is_valid(&line));
        let sets: [&[usize]; 5] = [
            &[],
            &[3, 11],
            &[9, 15, 23],
            &[5, 11, 18, 30, 47],
            &[40, 41, 42, 43],
        ];
        for at in sets {
            let erased = erase(&line, at);
            let t = Template::parse(&erased, conta::LEN, |_| false).unwrap();
            check(&Conta, &t, &line, at, bill_is_valid);
        }
        assert!(conta::describe(&line).contains(&("valor", "123.45".to_string())));
    }
}

#[test]
fn published_examples_hold() {
    // NF-e taxpayer manual, hashCSRT section: a key in the current layout.
    let key = "41180678393592000146558900000006041028190697";
    assert!(key_is_valid(key));
    assert_eq!(Solver::new(&format(), &key_template(key)).count(0), 1);
    // FEBRABAN collection layout, version 8, sections 08 and 10: general check digit.
    let code = "8220000215048200974123220154098290108605940";
    let digits: Vec<u32> = code.bytes().map(|b| u32::from(b) - 48).collect();
    assert_eq!((bill_dv(&digits, false), bill_dv(&digits, true)), (1, 0));
}

#[test]
fn letters_in_the_cnpj_start_in_july_2026() {
    let count = |aamm: &str| {
        let s = format!("35{aamm}12ABC34501DE3555001000000001112345678?");
        Solver::new(&format(), &key_template(&s)).count(0)
    };
    assert_eq!((count("2606"), count("2607")), (0, 1));
}
