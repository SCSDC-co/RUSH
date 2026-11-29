use miette::IntoDiagnostic;

use crate::shell::Shell;
use std::{env, fs, io::Write, path::PathBuf};

pub fn pwd(shell: &mut Shell, _args: &[String], out: &mut dyn Write) -> miette::Result<i32> {
    writeln!(out, "{}", shell.cwd.display()).into_diagnostic()?;

    Ok(0)
}

pub fn echo(_shell: &mut Shell, args: &[String], out: &mut dyn Write) -> miette::Result<i32> {
    let mut newline = true;
    let mut interpret_escapes = true;
    let mut args = args;

    while let Some(arg) = args.first() {
        if arg == "--" {
            args = &args[1..];
            break;
        }

        let Some(flags) = arg.strip_prefix('-') else {
            break;
        };

        if flags.is_empty() || !flags.chars().all(|flag| matches!(flag, 'n' | 'e' | 'E')) {
            break;
        }

        for flag in flags.chars() {
            match flag {
                'n' => newline = false,
                'e' => interpret_escapes = true,
                'E' => interpret_escapes = false,
                _ => unreachable!(),
            }
        }

        args = &args[1..];
    }

    let mut text = args.join(" ");

    if interpret_escapes {
        text = expand_escapes(&text);
    }

    if newline {
        writeln!(out, "{text}").into_diagnostic()?;
    } else {
        write!(out, "{text}").into_diagnostic()?;
    }

    Ok(0)
}

fn expand_escapes(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut chars = input.chars();

    while let Some(character) = chars.next() {
        if character != '\\' {
            output.push(character);
            continue;
        }

        match chars.next() {
            Some('n') => output.push('\n'),
            Some('t') => output.push('\t'),
            Some('r') => output.push('\r'),
            Some('a') => output.push('\x07'),
            Some('b') => output.push('\x08'),
            Some('e') => output.push('\x1b'),
            Some('f') => output.push('\x0c'),
            Some('v') => output.push('\x0b'),
            Some('\\') => output.push('\\'),
            Some('"') => output.push('"'),
            Some('\'') => output.push('\''),
            Some(other) => {
                output.push('\\');
                output.push(other);
            }
            None => output.push('\\'),
        }
    }

    output
}

pub fn cd(shell: &mut Shell, args: &[String], _out: &mut dyn Write) -> miette::Result<i32> {
    let path = if args.is_empty() || args[0] == "~" {
        &shell.home_dir
    } else {
        &PathBuf::from(&args[0])
    };

    let path = std::fs::canonicalize(path).into_diagnostic()?;

    env::set_current_dir(&path).into_diagnostic()?;
    shell.cwd = path;

    Ok(0)
}

pub fn exit(shell: &mut Shell, _args: &[String], out: &mut dyn Write) -> miette::Result<i32> {
    writeln!(out, "Bye!").into_diagnostic()?;
    shell.quit = true;

    Ok(0)
}

pub fn help(_shell: &mut Shell, _args: &[String], out: &mut dyn Write) -> miette::Result<i32> {
    writeln!(out, "RUSH {}", env!("CARGO_PKG_VERSION")).into_diagnostic()?;

    for builtin in super::BUILTINS {
        writeln!(out, "  - {builtin}").into_diagnostic()?;
    }

    Ok(0)
}

pub fn history(shell: &mut Shell, args: &[String], out: &mut dyn Write) -> miette::Result<i32> {
    let history_file = fs::read_to_string(&shell.history_file).into_diagnostic()?;

    let entries: Option<usize> = if args.is_empty() {
        None
    } else {
        Some(args[0].parse().into_diagnostic()?)
    };

    let mut lines = history_file.lines();

    lines.next();

    let mut lines: Vec<&str> = lines.collect();

    if let Some(n) = entries {
        lines = lines.into_iter().take(n).collect();
    }

    for line in lines {
        writeln!(out, "{line}").into_diagnostic()?;
    }

    Ok(0)
}
