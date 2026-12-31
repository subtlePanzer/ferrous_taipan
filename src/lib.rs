// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

pub mod chunk;
pub mod compiler;
pub mod debug;
pub mod utils;
pub mod value;
pub mod vm;

use std::{
    io::{
        self,
        ErrorKind::{NotFound, PermissionDenied},
    },
    process,
};

use crate::vm::InterpretResult;
use crate::compiler::Compiler;

pub fn repl<W: std::io::Write>(out: &mut W) -> Result<(), std::io::Error> {
    let mut line_in = String::new();

    loop {
        write!(out, "> ")?;

        io::stdin()
            .read_line(&mut line_in)
            .expect("Try read line for repl"); // Double check if this needs expect

        if line_in.len() == 0 {
            write!(out, "\n")?;
            break;
        }

        interpret(&line_in);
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
            let result: InterpretResult = interpret(&src);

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

fn interpret(src: &str) -> InterpretResult {
    let mut compiler: Compiler = compiler::Compiler::new();
    
    compiler.compile(src);

    todo!()
}
