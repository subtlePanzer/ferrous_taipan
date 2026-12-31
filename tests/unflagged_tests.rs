// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

#[cfg(test)]

mod tests {
    use ferrous_taipan::chunk::{Chunk, OpCode};
    use ferrous_taipan::debug::disassemble_chunk;
    use ferrous_taipan::vm::VM;

    #[test]
    #[cfg(feature = "default")]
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
    #[cfg(feature = "default")]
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
    #[cfg(feature = "default")]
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
    #[cfg(feature = "default")]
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
    #[cfg(feature = "default")]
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

    #[test]
    fn binary_ops() {
        let mut buf_vm: Vec<u8> = Vec::new();
        let mut buf_disassembly: Vec<u8> = Vec::new();

        let mut vm: VM = VM::new(&mut buf_vm);

        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 1);
        chunk.write_constant(3.4f64, 1);

        chunk.write_chunk(OpCode::OpAdd, 1);

        chunk.write_constant(5.6f64, 1);
        chunk.write_chunk(OpCode::OpDivide, 1);

        chunk.write_chunk(OpCode::OpNegate, 1);
        chunk.write_chunk(OpCode::OpReturn, 1);
        disassemble_chunk(&mut buf_disassembly, &chunk, "test chunk").unwrap();

        vm.interpret(&chunk).unwrap();

        let out_vm = String::from_utf8(buf_vm).unwrap();
        let out_dis = String::from_utf8(buf_disassembly).unwrap();

        assert_eq!(out_vm, "-0.821429\n");
        assert_eq!(
            out_dis,
            "== test chunk ==
0000    1 OP_CONSTANT         0 '1.2'
0002    | OP_CONSTANT         1 '3.4'
0004    | OP_NEGATE
0005    | OP_CONSTANT         2 '5.6'
0007    | OP_DIVIDE
0008    | OP_NEGATE
0009    | OP_RETURN
"
        )
    }
}
