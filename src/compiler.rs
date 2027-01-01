use crate::scanner::{Scanner, Token, TokenType};

pub trait Compiler {
    fn new() -> Self;

    fn compile<W: std::io::Write>(&mut self, out: &mut W, src: &str);

    fn get_scanner(&mut self) -> &Scanner;
}

pub struct StackCompiler {
    scanner: Scanner,
}

impl Compiler for StackCompiler {
    fn new() -> StackCompiler {
        StackCompiler {
            scanner: Scanner::new(),
        }
    }

    fn compile<W: std::io::Write>(&mut self, out: &mut W, src: &str) {
        self.scanner.init_scanner(src);

        let mut line: i64 = -1;
        loop {
            let token: Token = self.scanner.scan_next_token();
            if token.line != line {
                write!(out, "{:>4} ", token.line).expect("Write to console");
                line = token.line;
            } else {
                write!(out, "   | ").expect("Write to console");
            }

            write!(
                out,
                "{:>2} '{:.*}'\n",
                token.token_type as u8, token.lexeme.len(), token.lexeme
            )
            .expect("Write to console");

            if token.token_type == TokenType::EOF {
                break;
            }
        }
    }

    fn get_scanner(&mut self) -> &Scanner {
        return &self.scanner;
    }
}

// pub struct RegisterCompiler {
//     scanner: Scanner,
// }

// impl Compiler for RegisterCompiler {
//     fn new() -> RegisterCompiler {
//         RegisterCompiler {
//             scanner: Scanner::new(),
//         }
//     }

//     fn compile<W: std::io::Write>(&mut self, out: &mut W, src: &str) {
//         unimplemented!()
//     }

//     fn get_scanner(&mut self) -> &Scanner {
//         return &self.scanner;
//     }
// }
