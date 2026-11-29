use pest::iterators::Pair;

use crate::shell::parser::Rule;

pub mod command;

#[derive(Debug)]
pub enum RushAst {
    Command { name: String, args: Vec<String> },
}

impl RushAst {
    pub fn eval(&self, shell: &mut crate::shell::Shell) -> i32 {
        match self {
            Self::Command { name, args } => {
                match super::execute_command::execute_command(shell, name, args) {
                    Ok(status) => status,
                    Err(e) => {
                        eprintln!("{e}");
                        1
                    }
                }
            }
        }
    }
}

impl TryFrom<Pair<'_, Rule>> for RushAst {
    type Error = miette::Error;

    fn try_from(pair: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        match pair.as_rule() {
            Rule::command => {
                let mut inner = pair.into_inner();

                let name = inner
                    .next()
                    .ok_or_else(|| miette::miette!("Missing command name"))?
                    .to_string();

                let args: Vec<String> = inner
                    .map(|i| {
                        let value = i.into_inner().next().unwrap().as_str();

                        value
                            .strip_circumfix("\"", "\"")
                            .unwrap_or(value)
                            .to_string()
                    })
                    .collect();

                Ok(RushAst::Command { name, args })
            }
            rule => miette::bail!("Expected command, got {rule:?}"),
        }
    }
}
