use std::{
    io::{self, ErrorKind},
    os::fd::OwnedFd,
    process::{Child, ChildStdout, Command, Stdio},
};

use crate::{
    errors::RushError,
    rush_error,
    shell::{Shell, parser::ast::command::SimpleCommand},
};

/// Spawns an external command connected to the given stdin and stdout.
pub fn spawn_external(
    name: &str,
    args: &[String],
    stdin: Stdio,
    stdout: Stdio,
) -> io::Result<Child> {
    Command::new(name)
        .args(args)
        .stdin(stdin)
        .stdout(stdout)
        .spawn()
}

/// Executes a pipeline (a single command is a pipeline of length one).
///
/// All external commands are spawned before waiting on any of them, so they
/// actually run concurrently and the kernel pipe is the only thing carrying
/// data between them.
pub fn execute_pipeline(shell: &mut Shell, commands: &[SimpleCommand]) -> Result<i32, RushError> {
    let Some(first) = commands.first() else {
        return Ok(0);
    };

    if let Some(builtin) = commands
        .iter()
        .skip(1)
        .find(|command| shell.is_builtin(&command.name))
    {
        return Err(RushError::Message(format!(
            "builtin `{}` is only supported as the first command of a pipeline",
            builtin.name
        )));
    }

    if let Some(builtin) = shell.find_builtin(&first.name) {
        if commands.len() > 1 && !builtin.pipeline_safe {
            return Err(RushError::Message(format!(
                "builtin `{}` cannot be used in a pipeline",
                first.name
            )));
        }

        if commands.len() == 1 {
            let mut stdout = io::stdout().lock();
            let status = shell.execute_builtin(&first.name, &first.args, &mut stdout)?;

            return Ok(status.unwrap_or(0));
        }

        // The builtin runs in this process, so we create the first pipe by hand
        // and give its read end to the first external command.
        let (reader, mut writer) = io::pipe()?;
        let reader: OwnedFd = reader.into();

        let Some(mut children) = spawn_externals(&commands[1..], Stdio::from(reader))? else {
            return Ok(127);
        };

        let builtin_result = shell.execute_builtin(&first.name, &first.args, &mut writer);
        drop(writer);

        let last_status = wait_all(&mut children)?;

        if let Err(error) = builtin_result
            && !is_broken_pipe(&error)
        {
            return Err(error.into());
        }

        return Ok(last_status);
    }

    let Some(mut children) = spawn_externals(commands, Stdio::inherit())? else {
        return Ok(127);
    };

    wait_all(&mut children)
}

fn spawn_externals(
    commands: &[SimpleCommand],
    first_stdin: Stdio,
) -> Result<Option<Vec<Child>>, RushError> {
    let mut children: Vec<Child> = Vec::with_capacity(commands.len());
    let mut previous_stdout: Option<ChildStdout> = None;
    let mut first_stdin = Some(first_stdin);

    for (index, command) in commands.iter().enumerate() {
        let stdin = if index == 0 {
            first_stdin.take().expect("the first command has a stdin")
        } else {
            previous_stdout
                .take()
                .map(Stdio::from)
                .unwrap_or_else(Stdio::inherit)
        };

        let stdout = if index + 1 == commands.len() {
            Stdio::inherit()
        } else {
            Stdio::piped()
        };

        match spawn_external(&command.name, &command.args, stdin, stdout) {
            Ok(mut child) => {
                previous_stdout = child.stdout.take();
                children.push(child);
            }
            Err(error) => {
                for mut child in children.drain(..) {
                    let _ = child.kill();
                    let _ = child.wait();
                }

                if error.kind() == ErrorKind::NotFound {
                    rush_error!("command not found: {}", command.name);
                    return Ok(None);
                }

                return Err(error.into());
            }
        }
    }

    Ok(Some(children))
}

fn wait_all(children: &mut [Child]) -> Result<i32, RushError> {
    let last_index = children.len().saturating_sub(1);
    let mut last_status = 0;

    for (index, child) in children.iter_mut().enumerate() {
        let status = child.wait()?;

        if index == last_index {
            last_status = status.code().unwrap_or(1);
        }
    }

    Ok(last_status)
}

fn is_broken_pipe(error: &miette::Report) -> bool {
    error
        .downcast_ref::<io::Error>()
        .is_some_and(|error| error.kind() == ErrorKind::BrokenPipe)
}
