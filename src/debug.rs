// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

use crate::{
    chunk::{Chunk, OpCode},
    value::write_value,
};

pub fn disassemble_chunk<W: std::io::Write + ?Sized>(
    out: &mut W,
    chunk: &Chunk,
    name: &str,
) -> Result<(), std::io::Error> {
    writeln!(out, "== {name} ==")?;

    let mut offset: i64 = 0;
    while (offset as usize) < chunk.len() {
        offset = disassemble_instruction(out, chunk, offset)?;
    }

    Ok(())
}

pub fn disassemble_instruction<W: std::io::Write + ?Sized>(
    out: &mut W,
    chunk: &Chunk,
    offset: i64,
) -> Result<i64, std::io::Error> {
    write!(out, "{offset:04} ")?;

    if offset > 0 && chunk.get_line(offset) == chunk.get_line(offset - 1) {
        write!(out, "   | ")?;
    } else {
        let line = chunk.get_line(offset);
        write!(out, "{line:>4} ")?;
    }

    let instruction: u8 = chunk.get_byte(offset as usize);
    match OpCode::try_from(instruction) {
        Ok(OpCode::OpReturn) => simple_instruction(out, "OP_RETURN", offset),
        Ok(OpCode::OpConstant) => constant_instruction(out, "OP_CONSTANT", chunk, offset),
        Ok(OpCode::OpConstantLong) => {
            long_constant_instruction(out, "OP_CONSTANT_LONG", chunk, offset)
        }
        Ok(OpCode::OpNegate) => simple_instruction(out, "OP_NEGATE", offset),
        Ok(OpCode::OpAdd) => simple_instruction(out, "OP_NEGATE", offset),
        Ok(OpCode::OpSubtract) => simple_instruction(out, "OP_SUBTRACT", offset),
        Ok(OpCode::OpMultiply) => simple_instruction(out, "OP_MULTIPLY", offset),
        Ok(OpCode::OpDivide) => simple_instruction(out, "OP_DIVIDE", offset),
        Err(unknown) => {
            writeln!(out, "Unknown opcode {unknown}")?;
            Ok(offset + 1)
        }
    }
}

pub fn simple_instruction<W: std::io::Write + ?Sized>(
    out: &mut W,
    name: &str,
    offset: i64,
) -> Result<i64, std::io::Error> {
    writeln!(out, "{name}")?;
    Ok(offset + 1)
}

pub fn constant_instruction<W: std::io::Write + ?Sized>(
    out: &mut W,
    name: &str,
    chunk: &Chunk,
    offset: i64,
) -> Result<i64, std::io::Error> {
    let offset_incr: usize = offset as usize + 1usize; // stop panic
    let constant: u8 = chunk.get_byte(offset_incr);

    write!(out, "{name:<16} {constant:>4} '")?;
    write_value(
        out,
        chunk
            .get_constant_values()
            .get_value(constant.try_into().unwrap()),
    )?;
    write!(out, "'\n")?;

    Ok(offset + 2)
}

pub fn long_constant_instruction<W: std::io::Write + ?Sized>(
    out: &mut W,
    name: &str,
    chunk: &Chunk,
    offset: i64,
) -> Result<i64, std::io::Error> {
    let constant1: u32 = chunk.get_byte((offset + 1) as usize) as u32;
    let constant2: u32 = chunk.get_byte((offset + 2) as usize) as u32;
    let constant3: u32 = chunk.get_byte((offset + 3) as usize) as u32;

    let index: u32 = constant1 | (constant2 << 8) | (constant3 << 16);

    write!(out, "{name:<16} {index:>8} '")?;
    write_value(out, chunk.get_constant_values().get_value(index as usize))?;
    write!(out, "'\n")?;

    Ok(offset + 4)
}
