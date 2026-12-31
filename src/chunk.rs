// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

use crate::value::{Value, ValueArray};

const U24_MAX: u32 = 16777215;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCode {
    OpReturn,
    OpConstant,
    OpConstantLong,
    OpNegate,
    OpAdd,
    OpSubtract,
    OpMultiply,
    OpDivide,
}

impl TryFrom<u8> for OpCode {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OpReturn),
            1 => Ok(Self::OpConstant),
            2 => Ok(Self::OpConstantLong),
            3 => Ok(Self::OpNegate),
            4 => Ok(Self::OpAdd),
            5 => Ok(Self::OpSubtract),
            6 => Ok(Self::OpMultiply),
            7 => Ok(Self::OpDivide),
            other => Err(other),
        }
    }
}

impl From<OpCode> for u8 {
    fn from(o: OpCode) -> u8 {
        o as u8
    }
}

pub struct Chunk {
    code: Vec<u8>,
    constants: ValueArray,
    lines: Vec<i64>,
}

impl Chunk {
    pub fn new() -> Chunk {
        Chunk {
            code: Vec::new(),
            constants: ValueArray::new(),
            lines: Vec::new(),
        }
    }

    pub fn write_chunk(&mut self, byte: impl Into<u8>, line: i64) {
        let byte = byte.into();
        self.code.push(byte);

        self.append_line(line);
    }

    pub fn write_constant(&mut self, val: Value, line: i64) {
        let index = self.add_constant(val);

        if index <= u8::MAX as usize {
            self.write_chunk(OpCode::OpConstant, line);
            self.write_chunk(index as u8, line);
        } else if index <= U24_MAX as usize {
            self.write_chunk(OpCode::OpConstantLong, line);
            self.write_chunk((index & 0xff) as u8, line);
            self.write_chunk(((index >> 8) & 0xff) as u8, line);
            self.write_chunk(((index >> 16) & 0xff) as u8, line);
        } else {
            // Error, too many constants
            panic!("Too many constants"); // Todo: fix
        }
    }

    pub fn add_constant(&mut self, val: Value) -> usize {
        self.constants.write_value_array(val);

        self.constants.len() - 1
    }

    pub fn len(&self) -> usize {
        self.code.len()
    }

    pub fn get_byte(&self, offset: usize) -> u8 {
        self.code[offset]
    }

    pub fn get_constant_values(&self) -> &ValueArray {
        &self.constants
    }

    fn append_line(&mut self, line: i64) {
        if self.lines.len() == 0 {
            self.lines.push(line);
            return;
        }

        let last_index = self.lines.len() - 1;

        if self.lines[last_index] < 0 && self.lines[last_index - 1] == line {
            self.lines[last_index] = self.lines[last_index] - 1;
        } else if self.lines[last_index] == line {
            self.lines.push(-1);
        } else {
            self.lines.push(line);
        }
    }

    pub fn get_line(&self, index: i64) -> i64 {
        let mut curr: i64 = 0;
        let mut last: i64 = -1;

        for i in 0..self.lines.len() {
            let entry = self.lines[i];
            if entry >= 0 {
                last = entry;
                if curr == index {
                    return last;
                }

                curr += 1;
            } else {
                let repeat = -entry;
                if index >= curr && index < (curr + repeat) {
                    return last;
                }

                curr += repeat;
            }
        }

        -1
    }
}
