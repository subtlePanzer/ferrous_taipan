// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

use crate::{
    chunk::{Chunk, OpCode},
    value::{Value, write_value},
};

pub struct VM<'a> {
    pub chunk: Option<&'a Chunk>,
    ip: usize,
    out: &'a mut dyn std::io::Write,
    stack: Vec<Value>,
}

pub enum InterpretResult {
    InterpretOk,
    InterpretCompileError,
    InterpretRuntimeError,
}

impl<'a> VM<'a> {
    pub fn new<W: std::io::Write>(out: &'a mut W) -> VM<'a> {
        VM {
            chunk: None,
            ip: 0,
            out: out,
            stack: Vec::new(),
        }
    }

    pub fn interpret(&mut self, chunk: &'a Chunk) -> Result<InterpretResult, std::io::Error> {
        self.chunk = Some(chunk);
        self.ip = 0; // used as byte offset relative to start of code
        self.run()
    }

    fn read_byte(&mut self) -> u8 {
        self.ip += 1;
        self.chunk.expect("Read chunk byte").get_byte(self.ip - 1)
    }

    fn read_3_bytes(&mut self) -> u32 {
        self.ip += 3;
        let chunk = self.chunk.expect("Read 3 chunk bytes");

        chunk.get_byte(self.ip - 3) as u32
            | ((chunk.get_byte(self.ip - 2) as u32) << 8)
            | ((chunk.get_byte(self.ip - 1) as u32) << 16)
    }

    fn read_constant(&mut self) -> Value {
        let index = self.read_byte();
        self.chunk
            .expect("Get chunk values")
            .get_constant_values()
            .get_value(index as usize)
    }

    fn read_long_constant(&mut self) -> Value {
        let index = self.read_3_bytes();
        self.chunk
            .expect("Get chunk values")
            .get_constant_values()
            .get_value(index as usize)
    }

    pub fn run(&mut self) -> Result<InterpretResult, std::io::Error> {
        #[cfg(feature = "DEBUG_TRACE_EXECUTION")]
        {
            use crate::debug::disassemble_instruction;

            write!(out, "          ");
            for slot in self.stack {
                write!(out, "[ ")?;
                write_value(out, slot)?;
                write!(out, " ]");
            }
            write!(out, "\n");

            disassemble_instruction(
                self.out,
                self.chunk.expect("Disassemble chunk"),
                self.ip as i64,
            );
        }

        loop {
            let instruction = self.read_byte().try_into();
            match instruction {
                Ok(OpCode::OpReturn) => {
                    write_value(self.out, self.stack.pop().expect("Bad expect"))?;
                    write!(self.out, "\n")?;
                    return Ok(InterpretResult::InterpretOk);
                }
                Ok(OpCode::OpConstant) => {
                    let constant: Value = self.read_constant() as f64;
                    write_value(self.out, constant)?;
                    write!(self.out, "\n")?;
                    self.stack.push(constant);
                }
                Ok(OpCode::OpConstantLong) => {
                    let constant: Value = self.read_long_constant() as f64;
                    write_value(self.out, constant)?;
                    write!(self.out, "\n")?;
                    self.stack.push(constant);
                }
                Err(e) => {
                    eprintln!("Unknown Instruction: {e}");
                }
            }
        }
    }
}
