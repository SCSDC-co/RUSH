use pest::Parser;
use pest_derive::Parser;

use crate::errors;

pub mod ast;
pub mod execute_command;

#[derive(Parser)]
#[grammar = "src/shell/parser/grammar.pest"]
pub struct RushParser;

pub fn parse_command(input: &str) -> Result<Option<ast::RushAst>, errors::RushError> {
    let program = RushParser::parse(Rule::PROGRAM, input)
        .map_err(|error| errors::RushError::from(miette::Report::new(error.into_miette())))?
        .next()
        .ok_or_else(|| miette::miette!("Missing program"))?;

    match program.as_rule() {
        Rule::PROGRAM => {
            let command = program
                .into_inner()
                .find(|pair| pair.as_rule() == Rule::command);

            match command {
                Some(command) => Ok(Some(command.try_into()?)),
                None => Ok(None),
            }
        }
        _ => unreachable!(),
    }
}
