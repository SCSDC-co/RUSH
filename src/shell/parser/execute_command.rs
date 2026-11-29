use std::io::ErrorKind;

use crate::errors;

pub fn execute_command(
    shell: &mut crate::shell::Shell,
    name: &String,
    args: &Vec<String>,
) -> Result<i32, crate::errors::RushError> {
    if let Some(status) = shell.execute_builtin(&name, &args)? {
        return Ok(status);
    }

    let status = std::process::Command::new(&name).args(args).status();

    match status {
        Ok(s) => Ok(s.code().unwrap_or(1)),
        Err(e) => match e.kind() {
            ErrorKind::NotFound => {
                eprintln!(
                    "{}",
                    errors::RushError::Message(format!("command not found: {name}"))
                );

                Ok(127)
            }
            _ => Err(e.into()),
        },
    }
}
