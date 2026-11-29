use std::{env, fs::OpenOptions, io, path::PathBuf};

use miette::IntoDiagnostic;

use miette::Context;
use rustyline::{CompletionType, Config, Editor, error::ReadlineError};

use crate::errors;
use crate::rush_error;

pub mod builtins;
pub mod helper;
pub mod parser;

/// This is the shell, with all of his commands, and built-ins
#[derive(Debug)]
pub struct Shell {
    pub quit: bool,
    pub cwd: PathBuf,
    pub home_dir: PathBuf,
    pub history_file: PathBuf,
}

impl Shell {
    /// Creates a new shell
    pub fn new() -> io::Result<Self> {
        let home_dir = dirs::home_dir()
            .with_context(|| "Could not determine home directory")
            .map_err(io::Error::other)?;

        Ok(Shell {
            quit: false,
            cwd: env::current_dir()?,
            home_dir: home_dir.clone(),
            history_file: home_dir.join(".rush_history"),
        })
    }

    /// Runs the actual shell
    pub fn run(&mut self) -> Result<(), errors::RushError> {
        let mut last_status = 0;

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&self.history_file)
        {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }

        let config = Config::builder()
            .completion_type(CompletionType::Circular)
            .auto_add_history(true)
            .build();

        let mut rl = Editor::<helper::RushHelper, _>::with_config(config).into_diagnostic()?;

        if let Err(e) = rl.load_history(&self.history_file) {
            rush_error!("Failed to load history: {e}");
        }

        while !self.quit {
            let readline = rl.readline(&format!("{} | {last_status} > ", self.cwd.display()));

            match readline {
                Ok(i) => {
                    if i.is_empty() {
                        last_status = 0;
                        continue;
                    }

                    if let Err(e) = rl.append_history(&self.history_file) {
                        rush_error!("Failed to save history: {e}");
                    }

                    last_status = match parser::parse_command(i.as_str()) {
                        Ok(Some(ast)) => ast.eval(self),
                        Ok(None) => last_status,
                        Err(e) => {
                            eprintln!("{e}");
                            2
                        }
                    };
                }
                Err(ReadlineError::Interrupted) => {
                    last_status = 0;
                }
                Err(ReadlineError::Eof) => {
                    let mut stdout = io::stdout().lock();
                    builtins::implementation::exit(self, &[], &mut stdout)?;
                }
                Err(e) => {
                    rush_error!("Failed to read the line: {e}");
                    last_status = 1;
                }
            }
        }

        Ok(())
    }
}
