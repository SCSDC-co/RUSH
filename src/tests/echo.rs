use crate::shell::{Shell, builtins::implementation};

fn shell() -> Shell {
    Shell::new().expect("the test shell should be created")
}

fn args(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn run_echo(values: &[&str]) -> Vec<u8> {
    let mut shell = shell();
    let mut output = Vec::new();

    implementation::echo(&mut shell, &args(values), &mut output).expect("echo should succeed");

    output
}

#[test]
fn echo_joins_arguments_and_adds_a_newline() {
    assert_eq!(run_echo(&["hello", "world"]), b"hello world\n");
}

#[test]
fn echo_expands_common_escapes() {
    assert_eq!(run_echo(&["hello\\nworld"]), b"hello\nworld\n");
    assert_eq!(run_echo(&["a\\tb"]), b"a\tb\n");
    assert_eq!(run_echo(&["a\\\\b"]), b"a\\b\n");
}

#[test]
fn echo_supports_the_n_flag() {
    assert_eq!(run_echo(&["-n", "hello"]), b"hello");
    assert_eq!(run_echo(&["-ne", "a\\nb"]), b"a\nb");
}

#[test]
fn echo_supports_disabling_escapes_with_uppercase_e() {
    assert_eq!(run_echo(&["-E", "a\\nb"]), b"a\\nb\n");
}

#[test]
fn echo_stops_parsing_flags_after_double_dash() {
    assert_eq!(run_echo(&["--", "-n"]), b"-n\n");
}
