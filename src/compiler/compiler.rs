use crate::core::result::CompilerResult;
use crate::lexer::lexer::Lexer;
use crate::parser::Parser;
use crate::semantic::SemanticAnalyzer;
use crate::sir::Printer;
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
        println!("==============================");
        println!("Byngo Compiler");
        println!("==============================");

        println!("Reading source...");

        let source = SourceReader::read(path)?;

        println!("Lexing...");

        let mut lexer = Lexer::new(&source);
        let tokens = lexer.tokenize()?;

        println!("Generated {} tokens.", tokens.len());

        println!("==============================");
        println!("Tokens");
        println!("==============================");

        for token in &tokens {
            println!("{:?} -> '{}'", token.kind, token.lexeme);
        }

        println!("Parsing...");

        let mut parser = Parser::new(tokens);

        let ast = parser.parse()?;
        println!("Running semantic analysis...");

        let mut semantic = SemanticAnalyzer::new();

        semantic.analyze(&ast)?;
        println!("Generating SIR...");

        let mut builder = SirBuilder::new();

        let sir = builder
            .build_program(&ast)
            .map_err(crate::core::error::CompilerError::semantic)?;

        println!("Executing program...");

        let mut interpreter = crate::runtime::Interpreter::new();
        interpreter
            .run_module(&sir)
            .map_err(crate::core::error::CompilerError::runtime)?;

        Printer::print(&sir);

        //        println!("AST:");

        //      println!("{:#?}", ast);

        println!("Compilation successful.");

        Ok(())
    }
}
