use std::fs;
use std::path::Path;

use ember::repl::run_source;

fn run_example(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name);
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
    let mut out = Vec::new();
    run_source(&source, &mut out).unwrap_or_else(|e| panic!("example {name} failed: {e}"));
    String::from_utf8(out).expect("valid utf8 output")
}

#[test]
fn example_arithmetic() {
    assert_eq!(run_example("arithmetic.ember"), "25\n30\n5\n");
}

#[test]
fn example_conditionals() {
    assert_eq!(run_example("conditionals.ember"), "42\n17\ntrue\n");
}

#[test]
fn example_factorial() {
    assert_eq!(run_example("factorial.ember"), "120\n3628800\n");
}

#[test]
fn example_fibonacci() {
    assert_eq!(run_example("fibonacci.ember"), "0\n1\n13\n55\n");
}

#[test]
fn run_source_reports_parse_and_runtime_errors() {
    let mut out = Vec::new();
    let err = run_source("let x = (1 + 2;", &mut out).unwrap_err();
    assert!(err.contains("line 1:"), "unexpected error: {err}");

    let err = run_source("10 / 0;", &mut out).unwrap_err();
    assert!(err.contains("division by zero"), "unexpected error: {err}");

    let err = run_source(
        "fun loop_forever(n) { ret loop_forever(n + 1); } loop_forever(0);",
        &mut out,
    )
    .unwrap_err();
    assert!(
        err.contains("maximum recursion depth"),
        "unexpected error: {err}"
    );
}
