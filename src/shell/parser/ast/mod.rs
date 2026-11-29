use pest::iterators::Pair;

use crate::shell::parser::{Rule, ast::command::CommandAst};

pub mod command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RushAst {
    Command(CommandAst),
}

impl RushAst {
    pub fn eval(&self, shell: &mut crate::shell::Shell) -> i32 {
        match self {
            Self::Command(command) => command.eval(shell),
        }
    }
}

impl TryFrom<Pair<'_, Rule>> for RushAst {
    type Error = miette::Error;

    fn try_from(pair: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        match pair.as_rule() {
            Rule::command => {
                let inner = pair
                    .into_inner()
                    .next()
                    .ok_or_else(|| miette::miette!("Missing command"))?;

                Ok(Self::Command(CommandAst::try_from(inner)?))
            }
            rule => {
                miette::bail!("Expected command, got {rule:?}");
            }
        }
    }
}
