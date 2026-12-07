use crate::sir::{Instruction, Module};
use std::collections::HashSet;

/// Validates the structural correctness of a SIR control-flow graph.
pub struct SirVerifier;

impl SirVerifier {
    /// Validates every function and basic block in a module.
    pub fn verify_module(module: &Module) -> Result<(), String> {
        for function in &module.functions {
            Self::verify_function(function)?;
        }

        Ok(())
    }

    /// Validates the basic blocks and control-flow edges of one function.
    pub fn verify_function(function: &crate::sir::Function) -> Result<(), String> {
        if function.blocks.is_empty() {
            return Err(format!(
                "SIR verification: function '{}' has no basic blocks",
                function.name
            ));
        }

        let mut block_names = HashSet::new();

        for block in &function.blocks {
            if block.name.is_empty() {
                return Err(format!(
                    "SIR verification: function '{}' contains a block with an empty name",
                    function.name
                ));
            }

            if !block_names.insert(block.name.as_str()) {
                return Err(format!(
                    "SIR verification: duplicate block '{}' in function '{}'",
                    block.name, function.name
                ));
            }
        }

        if !block_names.contains("entry") {
            return Err(format!(
                "SIR verification: function '{}' has no entry block",
                function.name
            ));
        }

        for block in &function.blocks {
            Self::verify_block(function.name.as_str(), block, &block_names)?;
        }

        Ok(())
    }

    fn verify_block(
        function_name: &str,
        block: &crate::sir::Block,
        block_names: &HashSet<&str>,
    ) -> Result<(), String> {
        if block.instructions.is_empty() {
            return Err(format!(
                "SIR verification: block '{}' in function '{}' is empty and has no terminator",
                block.name, function_name
            ));
        }

        let last_index = block.instructions.len() - 1;

        for (index, instruction) in block.instructions.iter().enumerate() {
            if Self::is_terminator(instruction) && index != last_index {
                return Err(format!(
                    "SIR verification: instruction after terminator in block '{}' of function '{}'",
                    block.name, function_name
                ));
            }
        }

        let terminator = &block.instructions[last_index];

        if !Self::is_terminator(terminator) {
            return Err(format!(
                "SIR verification: block '{}' in function '{}' does not end with a terminator",
                block.name, function_name
            ));
        }

        match terminator {
            Instruction::Jump { target } => {
                Self::verify_target(function_name, &block.name, target, block_names)?;
            }
            Instruction::Branch {
                then_block,
                else_block,
                ..
            } => {
                Self::verify_target(function_name, &block.name, then_block, block_names)?;
                Self::verify_target(function_name, &block.name, else_block, block_names)?;
            }
            Instruction::Return { .. } => {}
            _ => unreachable!("terminator classification must be exhaustive"),
        }

        Ok(())
    }

    fn verify_target(
        function_name: &str,
        source_block: &str,
        target: &str,
        block_names: &HashSet<&str>,
    ) -> Result<(), String> {
        if !block_names.contains(target) {
            return Err(format!(
                "SIR verification: block '{}' in function '{}' targets unknown block '{}'",
                source_block, function_name, target
            ));
        }

        Ok(())
    }

    fn is_terminator(instruction: &Instruction) -> bool {
        matches!(
            instruction,
            Instruction::Jump { .. } | Instruction::Branch { .. } | Instruction::Return { .. }
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SirVerifier;
    use crate::sir::{Block, Function, Instruction, Module};

    fn block(name: &str, instructions: Vec<Instruction>) -> Block {
        let mut result = Block::new(name);
        for instruction in instructions {
            result.push(instruction);
        }
        result
    }

    fn function(blocks: Vec<Block>) -> Function {
        let mut result = Function::new("main", vec![]);
        for block in blocks {
            result.add_block(block);
        }
        result
    }

    fn return_block(name: &str) -> Block {
        block(name, vec![Instruction::Return { value: None }])
    }

    #[test]
    fn accepts_valid_single_block_function() {
        let function = function(vec![return_block("entry")]);
        assert!(SirVerifier::verify_function(&function).is_ok());
    }

    #[test]
    fn accepts_valid_branching_function() {
        let entry = block(
            "entry",
            vec![Instruction::Branch {
                condition: "condition".into(),
                then_block: "then".into(),
                else_block: "else".into(),
            }],
        );

        let function = function(vec![entry, return_block("then"), return_block("else")]);

        assert!(SirVerifier::verify_function(&function).is_ok());
    }

    #[test]
    fn rejects_function_without_blocks() {
        let error = SirVerifier::verify_function(&function(vec![])).unwrap_err();
        assert!(error.contains("has no basic blocks"));
    }

    #[test]
    fn rejects_missing_entry_block() {
        let error =
            SirVerifier::verify_function(&function(vec![return_block("start")])).unwrap_err();
        assert!(error.contains("has no entry block"));
    }

    #[test]
    fn rejects_duplicate_block_names() {
        let error = SirVerifier::verify_function(&function(vec![
            return_block("entry"),
            return_block("entry"),
        ]))
        .unwrap_err();

        assert!(error.contains("duplicate block 'entry'"));
    }

    #[test]
    fn rejects_empty_block() {
        let error = SirVerifier::verify_function(&function(vec![Block::new("entry")])).unwrap_err();

        assert!(error.contains("is empty"));
    }

    #[test]
    fn rejects_block_without_terminator() {
        let entry = block(
            "entry",
            vec![Instruction::LoadConst {
                destination: "value".into(),
                value: crate::sir::Value::Integer(1),
            }],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("does not end with a terminator"));
    }

    #[test]
    fn rejects_instruction_after_terminator() {
        let entry = block(
            "entry",
            vec![
                Instruction::Return { value: None },
                Instruction::Return { value: None },
            ],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("instruction after terminator"));
    }

    #[test]
    fn rejects_unknown_jump_target() {
        let entry = block(
            "entry",
            vec![Instruction::Jump {
                target: "missing".into(),
            }],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("targets unknown block 'missing'"));
    }

    #[test]
    fn rejects_unknown_branch_target() {
        let entry = block(
            "entry",
            vec![Instruction::Branch {
                condition: "condition".into(),
                then_block: "present".into(),
                else_block: "missing".into(),
            }],
        );

        let error = SirVerifier::verify_function(&function(vec![entry, return_block("present")]))
            .unwrap_err();

        assert!(error.contains("targets unknown block 'missing'"));
    }

    #[test]
    fn verifies_every_function_in_module() {
        let mut result = Module::new("test");
        result.add_function(function(vec![return_block("entry")]));
        result.add_function(function(vec![return_block("start")]));

        let error = SirVerifier::verify_module(&result).unwrap_err();
        assert!(error.contains("has no entry block"));
    }

    #[test]
    fn accepts_unreachable_but_structurally_valid_blocks() {
        let function = function(vec![return_block("entry"), return_block("unreachable")]);

        assert!(SirVerifier::verify_function(&function).is_ok());
    }

    #[test]
    fn rejects_empty_block_name() {
        let error = SirVerifier::verify_function(&function(vec![return_block("")])).unwrap_err();

        assert!(error.contains("empty name"));
    }

    #[test]
    fn interpreter_rejects_malformed_sir_before_execution() {
        let mut module = Module::new("test");
        let mut main = Function::new("main", vec![]);
        main.add_block(Block::new("entry"));
        module.add_function(main);

        let mut interpreter = crate::runtime::interpreter::Interpreter::new();
        let error = interpreter.run_module(&module).unwrap_err();

        assert!(error.contains("is empty"), "unexpected error: {error}");
    }

    #[test]
    fn native_generator_rejects_malformed_sir_before_generation() {
        let mut module = Module::new("test");
        let mut main = Function::new("main", vec![]);
        main.add_block(Block::new("entry"));
        module.add_function(main);

        let error = crate::backend::c::generator::CGenerator::generate(&module).unwrap_err();

        assert!(error.contains("is empty"), "unexpected error: {error}");
    }
}
