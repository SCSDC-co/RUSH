use miette::IntoDiagnostic;

mod errors;
mod shell;

#[cfg(test)]
mod tests;

fn main() -> Result<(), errors::RushError> {
    let mut shell = shell::Shell::new().into_diagnostic()?;

    shell.run()
}
