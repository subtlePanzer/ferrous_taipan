// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

// use std::env;
use std::io::stdout;
// use std::process;

use ferrous_taipan::chunk::Chunk;
use ferrous_taipan::chunk::OpCode;
use ferrous_taipan::debug::disassemble_chunk;
use ferrous_taipan::vm::VM;

fn main() {
    //     let args: Vec<String> = env::args().collect();

    //     let config = Config::build(&args).unwrap_or_else(|err| {
    //         eprintln!("Problem parsing arguments: {err}");
    //         process::exit(1);
    //     });

    //     // use config

    let mut binding = stdout();

    let mut vm: VM = VM::new(&mut binding);

    let mut chunk: Chunk = Chunk::new();

    chunk.write_constant(1.2f64, 1);
    chunk.write_constant(3.4f64, 1);

    chunk.write_chunk(OpCode::OpAdd, 1);

    chunk.write_constant(5.6f64, 1);
    chunk.write_chunk(OpCode::OpDivide, 1);

    chunk.write_chunk(OpCode::OpNegate, 1);
    chunk.write_chunk(OpCode::OpReturn, 1);
    disassemble_chunk(&mut stdout(), &chunk, "test chunk").unwrap();

    vm.interpret(&chunk).unwrap();
}

// struct Config {}

// impl Config {
//     fn build(args: &[String]) -> Result<Config, &'static str> {
//         if args.len() > 1 {
//             println!("Usage: clox [script]");
//         }

//         Ok(Config {})
//     }
// }
