// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use ferrous_taipan::chunk::Chunk;
    use ferrous_taipan::chunk::OpCode;
    use ferrous_taipan::vm::VM;

    #[test]
    fn negate_trace_exec() {
        let mut buf: Vec<u8> = Vec::new();
        let mut vm: VM = VM::new(&mut buf);

        let mut chunk: Chunk = Chunk::new();

        chunk.write_constant(1.2f64, 1);
        chunk.write_chunk(OpCode::OpNegate, 1);
        chunk.write_chunk(OpCode::OpReturn, 1);

        vm.interpret(&chunk).unwrap();

        let out = String::from_utf8(buf).unwrap();

        assert_eq!(out, "          
0000    1 OP_CONSTANT         0 '1.2'
          [ 1.2 ]
0002    | OP_NEGATE
          [ -1.2 ]
0003    | OP_RETURN
-1.2
")
    }
}
