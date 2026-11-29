use pest::Parser;
use pest_derive::Parser;

pub mod ast;
pub mod execute_command;

#[derive(Parser)]
#[grammar = "src/shell/parser/grammar.pest"]
pub struct RushParser;

pub fn parse_command(input: &str) -> anyhow::Result<ast::AstRush> {
    let command = RushParser::parse(Rule::PROGRAM, input)?
        .next()
        .ok_or_else(|| anyhow::anyhow!("Missing command"))?;

    command.try_into()
}
