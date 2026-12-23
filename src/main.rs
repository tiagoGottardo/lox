use core::fmt;
use std::env::args;
use std::fs;
use std::io::{self, Write};

use crate::exec::Program;
use crate::parser::Parser;
use crate::scanner::Scanner;

mod exec;
mod parser;
mod scanner;

fn main() -> std::process::ExitCode {
    match cli() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn cli() -> Result<(), LoxError> {
    match args().collect::<Vec<String>>().as_slice() {
        [_] => run_repl()?,
        [_, file_path] => run_file(file_path)?,
        _ => return Err(LoxError::Cli),
    }

    Ok(())
}

fn run_file(file_path: &str) -> Result<(), LoxError> {
    let file_content = fs::read_to_string(file_path)?;

    run(file_content)?;

    Ok(())
}

fn run_repl() -> Result<(), LoxError> {
    println!("Lox Interpreter Repl\n");

    loop {
        let mut line = String::new();

        print!("> ");
        io::stdout().flush()?;

        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(());
        }

        match run(line.to_owned()) {
            Ok(()) => {}
            Err(err) => eprintln!("{err}"),
        }
    }
}

fn run(input: String) -> Result<(), LoxError> {
    let mut scanner = Scanner::new(&input);

    let tokens = scanner.scan_tokens()?;

    let mut parser = Parser::new(tokens);

    let ast = parser.ast()?;

    let mut program = Program::new();

    // dbg!(&ast);
    // dbg!(&program);

    program.interpret(&ast)?;

    Ok(())
}

#[derive(Debug)]
enum LoxError {
    Io(io::Error),
    Cli,
    Syntax(usize, usize, String),
    Runtime(String),
}

impl From<io::Error> for LoxError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for LoxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Cli => write!(f, "Incorrect command. Check \"lox help\"."),
            Self::Syntax(line, pos, msg) => write!(f, "Syntax error on ({line}:{pos}): {msg}"),
            Self::Runtime(msg) => write!(f, "Runtime error: {msg}"),
        }
    }
}

impl std::error::Error for LoxError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}
