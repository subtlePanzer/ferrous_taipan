pub trait Compiler {
    fn compile(&mut self, _src: &str);
}

pub struct StackCompiler {}

impl Compiler for StackCompiler {
        fn compile(&mut self, _src: &str) {
                todo!()
        }
}

impl StackCompiler {
    pub fn new() -> StackCompiler {
        StackCompiler {  }
    }
}

pub struct RegisterCompiler {}

impl Compiler for RegisterCompiler {
        fn compile(&mut self, _src: &str) {
                unimplemented!()
        }
}

impl RegisterCompiler {
    pub fn new() -> RegisterCompiler {
        RegisterCompiler {  }
    }
}
