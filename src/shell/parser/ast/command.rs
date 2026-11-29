use pest::iterators::Pair;

use crate::shell::{
    Shell,
    parser::{Rule, execute_command},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleCommand {
    pub name: String,
    pub args: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandAst {
    Command(SimpleCommand),
    Pipeline(Vec<SimpleCommand>),
}

impl CommandAst {
    pub fn eval(&self, shell: &mut Shell) -> i32 {
        let result = match self {
            CommandAst::Command(command) => {
                execute_command::execute_pipeline(shell, std::slice::from_ref(command))
            }
            CommandAst::Pipeline(commands) => execute_command::execute_pipeline(shell, commands),
        };

        match result {
            Ok(status) => status,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        }
    }
}

fn parse_name_or_argument(pair: Pair<'_, Rule>) -> String {
    let value = pair
        .into_inner()
        .next()
        .expect("name and argument always contain a quoted or word pair")
        .as_str();

    value
        .strip_circumfix("\"", "\"")
        .unwrap_or(value)
        .to_string()
}

impl TryFrom<Pair<'_, Rule>> for CommandAst {
    type Error = miette::Error;

    fn try_from(pair: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        match pair.as_rule() {
            Rule::program => {
                let mut inner = pair.into_inner();

                let name = inner
                    .next()
                    .ok_or_else(|| miette::miette!("Missing command name"))
                    .map(parse_name_or_argument)?;

                let args = inner.map(parse_name_or_argument).collect();

                Ok(CommandAst::Command(SimpleCommand { name, args }))
            }
            Rule::pipe => {
                let commands = pair
                    .into_inner()
                    .map(|program| match Self::try_from(program)? {
                        CommandAst::Command(command) => Ok(command),
                        CommandAst::Pipeline(_) => {
                            Err(miette::miette!("Nested pipelines are not supported"))
                        }
                    })
                    .collect::<Result<Vec<_>, miette::Error>>()?;

                Ok(CommandAst::Pipeline(commands))
            }
            rule => {
                miette::bail!("Expected command, got {rule:?}");
            }
        }
    }
}
