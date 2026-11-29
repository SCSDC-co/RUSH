use crate::shell::parser::{
    ast::{
        RushAst,
        command::{CommandAst, SimpleCommand},
    },
    parse_command,
};

fn simple(name: &str, args: &[&str]) -> SimpleCommand {
    SimpleCommand {
        name: name.to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
    }
}

fn parse(input: &str) -> CommandAst {
    match parse_command(input).expect("input should parse") {
        Some(RushAst::Command(ast)) => ast,
        None => panic!("expected an AST, got None for {input:?}"),
    }
}

#[test]
fn parses_single_command() {
    assert_eq!(
        parse("echo hello world"),
        CommandAst::Command(simple("echo", &["hello", "world"]))
    );
}

#[test]
fn parses_command_without_arguments() {
    assert_eq!(parse("pwd"), CommandAst::Command(simple("pwd", &[])));
}

#[test]
fn parses_extra_whitespace() {
    assert_eq!(
        parse("  echo   hello    world  "),
        CommandAst::Command(simple("echo", &["hello", "world"]))
    );
}

#[test]
fn parses_quoted_arguments() {
    assert_eq!(
        parse("echo \"hello world\""),
        CommandAst::Command(simple("echo", &["hello world"]))
    );
}

#[test]
fn keeps_pipe_operator_inside_quotes() {
    assert_eq!(
        parse("echo \"a | b\""),
        CommandAst::Command(simple("echo", &["a | b"]))
    );
}

#[test]
fn parses_quoted_command_name() {
    assert_eq!(
        parse("\"echo\" hi"),
        CommandAst::Command(simple("echo", &["hi"]))
    );
}

#[test]
fn parses_a_pipeline() {
    assert_eq!(
        parse("echo hi | wc -c"),
        CommandAst::Pipeline(vec![simple("echo", &["hi"]), simple("wc", &["-c"])])
    );
}

#[test]
fn preserves_pipeline_order() {
    assert_eq!(
        parse("cat file | grep foo | wc -l"),
        CommandAst::Pipeline(vec![
            simple("cat", &["file"]),
            simple("grep", &["foo"]),
            simple("wc", &["-l"]),
        ])
    );
}

#[test]
fn parses_quoted_arguments_in_a_pipeline() {
    assert_eq!(
        parse("echo \"hello world\" | grep hello"),
        CommandAst::Pipeline(vec![
            simple("echo", &["hello world"]),
            simple("grep", &["hello"]),
        ])
    );
}

#[test]
fn parses_quoted_arguments_with_punctuation() {
    assert_eq!(
        parse("echo \"test, dhudshu\" | grep test"),
        CommandAst::Pipeline(vec![
            simple("echo", &["test, dhudshu"]),
            simple("grep", &["test"]),
        ])
    );
}

#[test]
fn ignores_empty_input() {
    assert!(parse_command("").unwrap().is_none());
    assert!(parse_command("   \t\n").unwrap().is_none());
}

#[test]
fn ignores_comments() {
    assert!(parse_command("# only a comment").unwrap().is_none());
    assert!(parse_command("   # indented comment").unwrap().is_none());
    assert_eq!(
        parse("echo hi # this is a comment"),
        CommandAst::Command(simple("echo", &["hi"]))
    );
}

#[test]
fn rejects_dangling_pipes() {
    assert!(parse_command("echo |").is_err());
    assert!(parse_command("| echo").is_err());
    assert!(parse_command("echo | | wc").is_err());
}
