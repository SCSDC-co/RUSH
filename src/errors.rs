use std::{fmt::Display, io};

#[derive(Debug)]
pub enum RushError {
    Message(String),
    Report(miette::Report),
}

#[macro_export]
macro_rules! rush_error {
    ($($arg:tt)*) => {
        eprintln!("Rush: {}", format_args!($($arg)*))
    };
}

impl Display for RushError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RushError::Message(e) => {
                write!(f, "Rush: {e}")
            }
            RushError::Report(e) => {
                write!(f, "{e}")
            }
        }
    }
}

impl From<String> for RushError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}

impl From<&str> for RushError {
    fn from(value: &str) -> Self {
        Self::Message(value.to_owned())
    }
}

impl From<io::Error> for RushError {
    fn from(value: io::Error) -> Self {
        Self::Message(value.to_string())
    }
}

impl From<miette::Report> for RushError {
    fn from(value: miette::Report) -> Self {
        Self::Report(value)
    }
}
