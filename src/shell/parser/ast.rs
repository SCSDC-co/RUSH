use pest::iterators::Pair;

use crate::shell::parser::Rule;

#[derive(Debug)]
pub enum AstRush {
    Command { name: String, args: Vec<String> },
}

impl AstRush {
    pub fn eval(&self, shell: &mut crate::shell::Shell) -> anyhow::Result<()> {
        match self {
            Self::Command { name, args } => {
                super::execute_command::execute_command(shell, name, args)?;
            }
        }

        Ok(())
    }
}

impl TryFrom<Pair<'_, Rule>> for AstRush {
    type Error = anyhow::Error;

    fn try_from(pair: Pair<'_, Rule>) -> Result<Self, Self::Error> {
        match pair.as_rule() {
            Rule::command => {
                let mut inner = pair.into_inner();

                let name = inner
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("Missing command name"))?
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

                Ok(AstRush::Command { name, args })
            }
            rule => anyhow::bail!("Expected command, got {rule:?}"),
        }
    }
}
