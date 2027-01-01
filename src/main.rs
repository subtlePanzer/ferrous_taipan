// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

use ferrous_taipan::repl;
use ferrous_taipan::run_file;
use std::env;
use std::io::ErrorKind;
use std::io::{stdin, stdout};
use std::process;

fn main() {
    let config = Config::build(env::args()).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {err}");
        process::exit(70);
    });

    match config.src {
        Some(src_str) => {
            run_file(src_str);
        }
        None => match repl(&mut stdout().lock(), &mut stdin().lock()) {
            Ok(_) => return,
            Err(err) => {
                if err.kind() == ErrorKind::BrokenPipe {
                    process::exit(0);
                } else {
                    eprintln!("An I/O error of type {:?} occurred.", err.kind());
                    process::exit(74);
                }
            }
        },
    };
}

struct Config {
    src: Option<String>,
}

impl Config {
    fn build(mut args: impl Iterator<Item = String>) -> Result<Config, &'static str> {
        args.next();

        let src: Option<String> = match args.next() {
            Some(arg) => Some(arg),
            None => None,
        };

        match args.next() {
            Some(_) => {
                println!("Usage: clox [script]");
                std::process::exit(64);
            }
            None => {
                ();
            }
        }

        Ok(Config { src: src })
    }
}
