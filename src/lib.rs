// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

pub mod chunk;
pub mod compiler;
pub mod debug;
pub mod scanner;
pub mod utils;
pub mod value;
pub mod vm;

use std::{
    io::{
        ErrorKind::{NotFound, PermissionDenied},
        stdout,
    },
    process,
};

use crate::compiler::Compiler;
use crate::vm::InterpretResult;

pub fn repl<W: std::io::Write, R: std::io::BufRead>(
    out: &mut W,
    input: &mut R,
) -> Result<(), std::io::Error> {
    let mut line_in = String::new();

    loop {
        write!(out, "> ")?;
        out.flush()?;

        line_in.clear();

        input
            .read_line(&mut line_in)
            .expect("Try read line for repl"); // Double check if this needs expect

        line_in = line_in.replace(&['\n', '\r', '\t'][..], "");

        if line_in.chars().count() == 0 {
            write!(out, "\n")?;
            break;
        }

        let mut compiler: compiler::StackCompiler = compiler::StackCompiler::new();
        interpret(&line_in, &mut compiler);
    }

    Ok(())
}

pub fn run_file(path: String) {
    let src_read = std::fs::read_to_string(&path);

    match src_read {
        Err(err) => match err.kind() {
            NotFound => {
                eprintln!("Could not find source file {}.", path);
                process::exit(66);
            }
            PermissionDenied => {
                eprintln!("Permission denied to access {}.", path);
                process::exit(77);
            }

            _ => {
                eprintln!(
                    "An unexpected filesystem error occurred when trying to read the source file {}.",
                    path
                );
                process::exit(74);
            }
        },
        Ok(src) => {
            let mut compiler: compiler::StackCompiler = compiler::StackCompiler::new();

            let result: InterpretResult = interpret(&src, &mut compiler);

            match result {
                InterpretResult::CompileError => {
                    eprintln!("A compile-time error occurred. Exiting...");
                    process::exit(65);
                }
                InterpretResult::RuntimeError => {
                    eprintln!("A runtime error occurred. Exiting...");
                    process::exit(70);
                }

                InterpretResult::Ok => return,
            }
        }
    }
}

fn interpret(src: &str, compiler: &mut impl Compiler) -> InterpretResult {
    let mut out = stdout().lock();
    compiler.compile(&mut out, src);

    InterpretResult::Ok
}
