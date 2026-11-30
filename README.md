<div align="center">

# RUSH

**A small Unix-like shell written in Rust.**

[Overview](#overview) · [Features](#features) · [Build](#build) · [Usage](#usage) · [Architecture](#architecture) · [Testing](#testing) · [Limitations](#limitations) · [Roadmap](#roadmap) · [License](#license)

</div>

## Overview

RUSH is an educational shell written in Rust. It parses command lines with a
[pest](https://pest.rs/) grammar, runs builtins in-process, and executes
external programs through the operating system.

Its main focus is a real pipeline implementation: every stage is spawned before
the shell waits on any of them, so the processes run concurrently and exchange
data through kernel pipes, just like `bash`, `zsh`, and other Unix shells do.

> RUSH is a learning project, not a POSIX-compliant or production-ready shell.
> See [Limitations](#limitations) for the exact scope.

## Features

- **Interactive REPL** built on [rustyline](https://github.com/kkawakam/rustyline):
  persistent history in `~/.rush_history`, circular filename completion,
  history hints, and bracket matching.
- **Pest-based parser** for commands, arguments, double-quoted strings,
  comments, and pipelines.
- **Builtins** executed in-process: `pwd`, `echo`, `cd`, `history`, `help`,
  `exit`.
- **External commands** resolved through `PATH`, with inherited stdin, stdout,
  and stderr.
- **Concurrent pipelines**: all external stages are spawned before waiting, and
  each `stdout` is wired to the next command's `stdin` with OS pipes.
- **Builtins in pipelines**: a builtin can be the first stage, so commands like
  `echo "hello" | grep hello` work as expected.
- **Exit status handling**: the prompt shows the last status, command-not-found
  returns `127`, parse errors return `2`, and `Ctrl-C` resets the prompt.
- **Diagnostics** powered by [miette](https://github.com/zkat/miette).
- **24 unit tests** covering the parser, the pipeline executor, and `echo`.

## Builtins

| Builtin | Aliases | Description |
| --- | --- | --- |
| `pwd` | | Print the current working directory. |
| `echo` | | Print its arguments. Supports `-n`, `-e`, `-E`, `--`, and escape sequences. |
| `cd [dir]` | | Change directory. No argument or `~` goes to the home directory. |
| `history [N]` | | Print the stored history, optionally limited to `N` entries. |
| `help` | `?` | List the available builtins. |
| `exit` | `quit` | Exit the shell. |

`echo` interprets escapes by default (zsh-like): `\n`, `\t`, `\r`, `\a`, `\b`,
`\e`, `\f`, `\v`, `\\`, `\"`, and `\'`. Use `-E` to disable escape
interpretation, `-e` to enable it explicitly, and `-n` to omit the trailing
newline.

## Build

RUSH requires a recent stable Rust toolchain with edition 2024 support and a
Unix-like operating system (Linux or macOS).

```bash
git clone https://github.com/SCSDC-co/RUSH.git
cd RUSH
cargo build --release
./target/release/rush
```

For development:

```bash
cargo run
```

## Usage

The prompt has the form:

```text
<current directory> | <last exit status> >
```

Example session:

```text
/home/user | 0 > pwd
/home/user
/home/user | 0 > echo "hello\nworld"
hello
world
/home/user | 0 > seq 1 5 | grep 3 | wc -l
1
/home/user | 0 > sleep 2 | sleep 2
/home/user | 0 > exit
Bye!
```

The last pipeline completes in about two seconds, not four: both `sleep`
processes run at the same time.

## Architecture

```text
src/
├── main.rs                     # entry point
├── errors.rs                   # RushError and the rush_error! macro
└── shell/
    ├── mod.rs                  # Shell state, REPL loop, prompt, history file
    ├── helper.rs               # rustyline completion, highlighting, hints
    ├── builtins/
    │   ├── mod.rs              # builtin registry and dispatch
    │   └── implementation.rs   # builtin implementations
    └── parser/
        ├── grammar.pest        # pest grammar
        ├── mod.rs              # parse_command entry point
        ├── ast/
        │   ├── mod.rs          # RushAst
        │   └── command.rs      # SimpleCommand, CommandAst
        └── execute_command.rs  # process spawning and pipeline execution
```

A command line goes through these steps:

1. `parse_command` parses the line into a `RushAst`.
2. `CommandAst::eval` calls `execute_pipeline`.
3. `execute_pipeline` spawns every external stage with `Stdio::piped()`, passes
   each `ChildStdout` to the next command's `stdin`, and waits for all of them.
   The pipeline status is the status of the last command.
4. Builtins write to a `&mut dyn Write`. When a builtin starts a pipeline,
   `std::io::pipe()` provides the first pipe and the builtin writes directly
   into it.

## Testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

The test suite lives in `src/tests/` and covers:

- `parser.rs`: AST shape, quoting, comments, pipeline order, malformed input.
- `executor.rs`: pipeline status, missing commands, builtins as first stage,
  and builtin output reaching external commands.
- `echo.rs`: argument joining, escape sequences, `-n`, `-E`, and `--`.

## Limitations

RUSH is intentionally small. The following features are **not** implemented.

### Parsing and syntax

- No redirections: `>`, `>>`, `<`, `2>`, `2>&1`, `&>`, or here-documents.
- No command separators or logical operators: `;`, `&&`, `||`.
- No background execution with `&`.
- No variable or environment expansion: `$VAR`, `${VAR}`, `$?`, `$!`.
- No `export`, `unset`, or `VAR=value command` prefixes.
- No globbing (`*`, `?`, `[...]`), brace expansion, or tilde expansion: only
  the literal `cd ~` form is handled.
- No command substitution (`$(...)` or backticks), arithmetic expansion,
  subshells, or grouping with `{ ...; }`.
- No line continuation and no multiline commands: each line is one pipeline.
- Only double quotes are supported. Single quotes, escaped quotes inside
  double-quoted strings, and quote concatenation (`"foo"bar`) are not parsed.
- No aliases, shell functions, `source`/`.`, or startup file (`.rushrc`).
- No scripting mode: `rush -c "..."` and `rush script.rush` are not supported.
- Comments start with `#` outside words; `#` inside a word is literal.

### Execution and shell semantics

- A pipeline returns only the status of its last command; there is no
  `pipefail` option.
- A child terminated by a signal is reported as status `1`, not `128 + signal`.
- Builtins can only be the first stage of a pipeline. `cd` and `exit` are
  rejected inside pipelines, and builtins do not read from stdin.
- No job control: no `jobs`, `fg`, `bg`, process groups, or suspended jobs.
  `Ctrl-C` resets the prompt; `Ctrl-D` exits the shell.
- `exit` ignores its arguments and always terminates the shell with status `0`.
- `cd` canonicalizes the target path (resolving symlinks), uses only its first
  argument, and does not support `cd -` or `$OLDPWD`.
- `history` is a simple dump of the history file. It has no search, clear,
  deduplication, or history expansion (`!!`, `!$`).
- `echo` is not bash-compatible: escapes are interpreted by default, and there
  is no `printf` builtin.
- The prompt is fixed; there is no `PS1`, theme, or runtime configuration.
- No support for Windows: the executor uses Unix file descriptors
  (`std::os::fd`).
- RUSH is not POSIX-compliant and has not been hardened for production use.

## Roadmap

Possible next steps, in rough order of usefulness:

- Output/input redirections (`>`, `>>`, `<`, and later `2>` / `2>&1`).
- Command lists and logical operators (`;`, `&&`, `||`).
- Environment variables and `export`.
- Globbing and tilde expansion.
- Script mode (`rush -c`, `rush script.rush`) and a startup file.
- Completion for builtins and `PATH` commands.
- Job control (`&`, `jobs`, `fg`, `bg`).

## License

RUSH is distributed under the GNU General Public License v3.0. See
[LICENSE](LICENSE) for the full text.

## Acknowledgements

RUSH is built with:

- [pest](https://pest.rs/) — parser generator
- [rustyline](https://github.com/kkawakam/rustyline) — line editing and history
- [miette](https://github.com/zkat/miette) — diagnostics
- [owo-colors](https://github.com/jam1garner/owo-colors) — terminal colors
- [dirs](https://github.com/dirs-dev/dirs-rs) — home directory lookup
