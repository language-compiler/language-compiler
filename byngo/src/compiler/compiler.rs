use crate::core::result::CompilerResult;
use crate::lexer::lexer::Lexer;
use crate::parser::Parser;
use crate::semantic::SemanticAnalyzer;
use crate::sir::SirBuilder;
use crate::source::SourceReader;

pub struct Compiler;

impl Compiler {
    pub fn new() -> Self {
        Self
    }

    pub fn compile_to_sir(&self, path: &str) -> CompilerResult<crate::sir::Module> {
        let source = SourceReader::read(path)?;

        let mut lexer = Lexer::new(&source);
        let tokens = lexer.tokenize()?;

        let mut parser = Parser::new(tokens);
        let ast = parser.parse()?;

        let mut semantic = SemanticAnalyzer::new();
        semantic.analyze(&ast)?;

        let mut builder = SirBuilder::new();
        builder
            .build_program(&ast)
            .map_err(crate::core::error::CompilerError::semantic)
    }

    pub fn compile(&self, path: &str) -> CompilerResult<()> {
        let sir = self.compile_to_sir(path)?;

        let mut interpreter = crate::runtime::Interpreter::new();
        interpreter
            .run_module(&sir)
            .map_err(crate::core::error::CompilerError::runtime)?;

        Ok(())
    }
}
