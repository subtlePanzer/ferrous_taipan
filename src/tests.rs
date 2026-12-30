// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

#[cfg(test)]

mod tests {
    use crate::chunk::{Chunk, OpCode};
    use crate::debug::disassemble_chunk;
    use crate::vm::VM;

    #[test]
    fn op_return() {
        let mut chunk: Chunk = Chunk::new();

        chunk.write_chunk(OpCode::OpReturn, 123);

        let mut buf: Vec<u8> = Vec::new();

        disassemble_chunk(&mut buf, &chunk, "test chunk").unwrap();

        let out = String::from_utf8(buf).unwrap();
        assert_eq!(
            out,
            "== test chunk ==
0000  123 OP_RETURN
"
        )
    }

    #[test]
    fn op_const() {
        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 123);

        let mut buf: Vec<u8> = Vec::new();

        disassemble_chunk(&mut buf, &chunk, "test chunk").unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert_eq!(
            out,
            "== test chunk ==
0000  123 OP_CONSTANT         0 '1.2'
"
        )
    }

    #[test]
    fn op_const_then_ret() {
        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 123);
        chunk.write_chunk(OpCode::OpReturn, 123);

        let mut buf: Vec<u8> = Vec::new();

        disassemble_chunk(&mut buf, &chunk, "test chunk").unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert_eq!(
            out,
            "== test chunk ==
0000  123 OP_CONSTANT         0 '1.2'
0002    | OP_RETURN
"
        )
    }

    #[test]
    fn execute_op_const() {
        let mut buf: Vec<u8> = Vec::new();

        let mut vm: VM = VM::new(&mut buf);

        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 1);
        chunk.write_chunk(OpCode::OpReturn, 1);

        vm.interpret(&chunk).unwrap();

        let out = String::from_utf8(buf).unwrap();

        assert_eq!(out, "1.2\n")
    }

    #[test]
    fn negate() {
        let mut buf: Vec<u8> = Vec::new();
        let mut vm: VM = VM::new(&mut buf);

        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 1);
        chunk.write_chunk(OpCode::OpNegate, 1);
        chunk.write_chunk(OpCode::OpReturn, 1);

        vm.interpret(&chunk).unwrap();

        let out = String::from_utf8(buf).unwrap();

        assert_eq!(out, "-1.2\n")

    }
}
