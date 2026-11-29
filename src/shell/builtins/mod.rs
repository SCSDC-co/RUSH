use std::{fmt::Display, io::Write};

pub mod implementation;

type BuiltinFn = fn(&mut super::Shell, &[String], &mut dyn Write) -> miette::Result<i32>;

pub struct Builtin {
    pub function: BuiltinFn,
    pub description: &'static str,
    pub aliases: &'static [&'static str],
    /// Whether the builtin can run as the first stage of a pipeline.
    ///
    /// Builtins that mutate the shell (`cd`, `exit`) can't: POSIX shells run
    /// them in a subshell, while here they would run in the main process.
    pub pipeline_safe: bool,
}

impl Display for Builtin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.aliases.join(", "), self.description)
    }
}

static BUILTINS: &[Builtin] = &[
    Builtin {
        function: implementation::pwd,
        description: "Print working directory",
        aliases: &["pwd"],
        pipeline_safe: true,
    },
    Builtin {
        function: implementation::echo,
        description: "Prints its arguments",
        aliases: &["echo"],
        pipeline_safe: true,
    },
    Builtin {
        function: implementation::cd,
        description: "Change the current directory",
        aliases: &["cd"],
        pipeline_safe: false,
    },
    Builtin {
        function: implementation::history,
        description: "Prints the last N history entries (if no one is provided the whole history is printed)",
        aliases: &["history"],
        pipeline_safe: true,
    },
    Builtin {
        function: implementation::exit,
        description: "Exits the shell",
        aliases: &["exit", "quit"],
        pipeline_safe: false,
    },
    Builtin {
        function: implementation::help,
        description: "Prints this help message",
        aliases: &["help", "?"],
        pipeline_safe: true,
    },
];

impl super::Shell {
    pub fn find_builtin(&self, name: &str) -> Option<&'static Builtin> {
        BUILTINS
            .iter()
            .find(|builtin| builtin.aliases.contains(&name))
    }

    pub fn is_builtin(&self, name: &str) -> bool {
        self.find_builtin(name).is_some()
    }

    pub fn execute_builtin(
        &mut self,
        name: &str,
        args: &[String],
        out: &mut dyn Write,
    ) -> miette::Result<Option<i32>> {
        if let Some(builtin) = self.find_builtin(name) {
            return Ok(Some((builtin.function)(self, args, out)?));
        }

        Ok(None)
    }
}
