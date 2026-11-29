use crate::shell::{
    Shell,
    parser::{ast::command::SimpleCommand, execute_command::execute_pipeline},
};

fn simple(name: &str, args: &[&str]) -> SimpleCommand {
    SimpleCommand {
        name: name.to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
    }
}

fn shell() -> Shell {
    Shell::new().expect("the test shell should be created")
}

#[test]
fn pipeline_status_is_the_last_command_status() {
    let mut shell = shell();

    let status = execute_pipeline(&mut shell, &[simple("false", &[]), simple("true", &[])])
        .expect("pipeline should run");
    assert_eq!(status, 0);

    let status = execute_pipeline(&mut shell, &[simple("true", &[]), simple("false", &[])])
        .expect("pipeline should run");
    assert_eq!(status, 1);
}

#[test]
fn missing_command_returns_127() {
    let mut shell = shell();

    let status = execute_pipeline(
        &mut shell,
        &[
            simple("rush-command-that-does-not-exist", &[]),
            simple("cat", &[]),
        ],
    )
    .expect("pipeline should run");

    assert_eq!(status, 127);
}

#[test]
fn builtin_can_start_a_pipeline() {
    let mut shell = shell();

    let status = execute_pipeline(&mut shell, &[simple("echo", &["hi"]), simple("cat", &[])])
        .expect("pipeline should run");

    assert_eq!(status, 0);
}

#[test]
fn builtin_output_is_piped_to_external_commands() {
    let mut shell = shell();

    let status = execute_pipeline(
        &mut shell,
        &[
            simple("echo", &["test, dhudshu"]),
            simple("grep", &["-q", "test"]),
        ],
    )
    .expect("pipeline should run");

    assert_eq!(status, 0);
}

#[test]
fn rejects_builtins_after_the_first_command() {
    let mut shell = shell();

    let result = execute_pipeline(&mut shell, &[simple("cat", &[]), simple("pwd", &[])]);

    assert!(result.is_err());
}

#[test]
fn rejects_mutating_builtins_in_a_pipeline() {
    let mut shell = shell();

    let result = execute_pipeline(&mut shell, &[simple("cd", &["/tmp"]), simple("cat", &[])]);

    assert!(result.is_err());
}
