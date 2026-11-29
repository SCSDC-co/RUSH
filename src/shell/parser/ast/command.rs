use pest::iterators::Pair;

use crate::shell::parser::Rule;

#[derive(Debug)]
pub enum CommandAst {
    Command {
        name: String,
        args: Vec<String>,
    },
    Pipe {
        left: Box<CommandAst>,
        right: Box<CommandAst>,
    },
}

// impl TryFrom<Pair<'_, Rule>> for CommandAst {
//     type Error = miette::Error;
//
//     fn try_from(pair: Pair<'_, Rule>) -> Result<Self, Self::Error> {
//         match pair.as_rule() {
//             Rule::command => {
//                 let mut inner = pair.into_inner();
//
//                 let name = inner
//                     .next()
//                     .ok_or_else(|| miette::anyhow!("Missing command name"))?
//                     .to_string();
//
//                 let args: Vec<String> = inner
//                     .map(|i| {
//                         let value = i.into_inner().next().unwrap().as_str();
//
//                         value
//                             .strip_circumfix("\"", "\"")
//                             .unwrap_or(value)
//                             .to_string()
//                     })
//                     .collect();
//
//                 Ok(AstRush::Command { name, args })
//             }
//             rule => miette::bail!("Expected command, got {rule:?}"),
//         }
//     }
// }
