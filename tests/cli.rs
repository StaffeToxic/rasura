use std::io::Write;
use std::process::{Command, Stdio};

fn rasura(args: &[&str], input: &str) -> (i32, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rasura"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let _ = stdin.write_all(input.as_bytes()); // fails when the program does not read it
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8(out.stdout).unwrap(),
    )
}

#[test]
fn exit_codes_tell_unique_none_ambiguous_and_misuse() {
    let code = |key: &str| rasura(&["nfe", key], "").0;
    assert_eq!(code("5206043300991100250655012000000780026730161?"), 0);
    assert_eq!(code("52060433009911002506550120000007800267301616"), 1);
    assert_eq!(code("520604330099110025065501200000078002673????5"), 3);
    assert_eq!(code("123"), 2);
}

#[test]
fn batch_survives_a_bad_line() {
    let input = "5206043300991100250655012000000780026730161?\n\nab\"c\n52060433009911002506550120000007800267301615\n";
    let (code, out) = rasura(&["nfe", "-"], input);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!((code, lines.len()), (3, 3));
    assert!(lines[0].starts_with("{\"linha\":1,\"total\":\"1\""));
    assert!(lines[1].starts_with("{\"linha\":3,\"erro\":"));
    assert!(lines[2].contains("\"linha\":4,\"total\":\"1\""));
}

#[test]
fn known_value_narrows_a_bill() {
    let line = &format!("8???0000001{}", "?".repeat(37));
    let total = |args: &[&str]| {
        let out = rasura(args, "").1;
        out.split('"').nth(3).unwrap().parse::<u128>().unwrap()
    };
    let free = total(&["conta", line, "--json"]);
    assert!(total(&["conta", line, "--json", "--valor", "123,45"]) < free);
}
