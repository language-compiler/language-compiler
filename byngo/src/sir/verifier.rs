use crate::sir::{Instruction, Module};
use std::collections::{HashMap, HashSet, VecDeque};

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

        Self::verify_temporaries(function)?;

        Ok(())
    }

    fn verify_temporaries(function: &crate::sir::Function) -> Result<(), String> {
        let mut block_indices = HashMap::new();
        for (index, block) in function.blocks.iter().enumerate() {
            block_indices.insert(block.name.as_str(), index);
        }

        let mut definitions: HashMap<&str, (usize, usize)> = HashMap::new();
        let mut uses: Vec<(&str, usize, usize)> = Vec::new();

        for (block_index, block) in function.blocks.iter().enumerate() {
            for (instruction_index, instruction) in block.instructions.iter().enumerate() {
                let (defined, referenced): (Option<&str>, Vec<&str>) = match instruction {
                    Instruction::LoadConst { destination, .. }
                    | Instruction::LoadVariable { destination, .. } => (Some(destination), vec![]),
                    Instruction::StoreVariable { source, .. } => (None, vec![source]),
                    Instruction::Add {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Subtract {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Multiply {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Divide {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Modulo {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Equal {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::NotEqual {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Less {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::LessEqual {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Greater {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::GreaterEqual {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::And {
                        destination,
                        left,
                        right,
                    }
                    | Instruction::Or {
                        destination,
                        left,
                        right,
                    } => (Some(destination), vec![left, right]),
                    Instruction::Not {
                        destination,
                        operand,
                    }
                    | Instruction::Negate {
                        destination,
                        operand,
                    }
                    | Instruction::ConvertToFloat {
                        destination,
                        operand,
                    }
                    | Instruction::ConvertToInteger {
                        destination,
                        operand,
                    }
                    | Instruction::StringLength {
                        destination,
                        operand,
                    }
                    | Instruction::TypeOf {
                        destination,
                        operand,
                    } => (Some(destination), vec![operand]),
                    Instruction::Call {
                        destination,
                        arguments,
                        ..
                    } => (
                        destination.as_deref(),
                        arguments.iter().map(String::as_str).collect(),
                    ),
                    Instruction::Branch { condition, .. } => (None, vec![condition]),
                    Instruction::Return { value } => (None, value.as_deref().into_iter().collect()),
                    Instruction::Jump { .. } => (None, vec![]),
                };

                if let Some(name) = defined {
                    if definitions
                        .insert(name, (block_index, instruction_index))
                        .is_some()
                    {
                        return Err(format!(
                            "SIR verification: temporary '{}' is defined more than once in function '{}'",
                            name, function.name
                        ));
                    }
                }

                for name in referenced {
                    uses.push((name, block_index, instruction_index));
                }
            }
        }

        let entry_index = *block_indices.get("entry").unwrap();
        let mut successors = vec![Vec::new(); function.blocks.len()];
        let mut predecessors = vec![Vec::new(); function.blocks.len()];

        for (index, block) in function.blocks.iter().enumerate() {
            let terminator = block.instructions.last().unwrap();
            let targets: Vec<&str> = match terminator {
                Instruction::Jump { target } => vec![target],
                Instruction::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    vec![then_block, else_block]
                }
                Instruction::Return { .. } => vec![],
                _ => unreachable!("structural verification checks block terminators"),
            };

            for target in targets {
                let target_index = block_indices[target];
                successors[index].push(target_index);
                predecessors[target_index].push(index);
            }
        }

        let mut reachable = HashSet::new();
        let mut queue = VecDeque::from([entry_index]);
        while let Some(index) = queue.pop_front() {
            if reachable.insert(index) {
                queue.extend(successors[index].iter().copied());
            }
        }

        let mut dominators: Vec<HashSet<usize>> = (0..function.blocks.len())
            .map(|index| {
                if index == entry_index {
                    HashSet::from([entry_index])
                } else if reachable.contains(&index) {
                    reachable.clone()
                } else {
                    HashSet::new()
                }
            })
            .collect();

        loop {
            let mut changed = false;
            for index in reachable.iter().copied() {
                if index == entry_index {
                    continue;
                }

                let mut incoming = predecessors[index]
                    .iter()
                    .copied()
                    .filter(|pred| reachable.contains(pred));

                let mut next = if let Some(first) = incoming.next() {
                    dominators[first].clone()
                } else {
                    HashSet::new()
                };

                for predecessor in incoming {
                    next.retain(|dominator| dominators[predecessor].contains(dominator));
                }
                next.insert(index);

                if next != dominators[index] {
                    dominators[index] = next;
                    changed = true;
                }
            }

            if !changed {
                break;
            }
        }

        // Unreachable blocks still need valid use-def relationships.
        // Compute dominators independently for each unreachable weakly
        // connected component, using its source blocks as roots.
        let mut visited_unreachable = HashSet::new();

        for seed in 0..function.blocks.len() {
            if reachable.contains(&seed) || visited_unreachable.contains(&seed) {
                continue;
            }

            let mut component = Vec::new();
            let mut component_queue = VecDeque::from([seed]);

            while let Some(index) = component_queue.pop_front() {
                if reachable.contains(&index) || !visited_unreachable.insert(index) {
                    continue;
                }

                component.push(index);
                component_queue.extend(successors[index].iter().copied());
                component_queue.extend(predecessors[index].iter().copied());
            }

            let component_set: HashSet<usize> = component.iter().copied().collect();
            let mut roots: Vec<usize> = component
                .iter()
                .copied()
                .filter(|index| {
                    predecessors[*index]
                        .iter()
                        .all(|predecessor| !component_set.contains(predecessor))
                })
                .collect();

            // A source component made entirely of cycles has no natural root.
            // Treat every block as a root rather than inventing dominance.
            if roots.is_empty() {
                roots.clone_from(&component);
            }

            for index in &component {
                dominators[*index] = if roots.contains(index) {
                    HashSet::from([*index])
                } else {
                    component_set.clone()
                };
            }

            loop {
                let mut changed = false;

                for index in component.iter().copied() {
                    if roots.contains(&index) {
                        continue;
                    }

                    let mut incoming = predecessors[index]
                        .iter()
                        .copied()
                        .filter(|predecessor| component_set.contains(predecessor));

                    let mut next = if let Some(first) = incoming.next() {
                        dominators[first].clone()
                    } else {
                        HashSet::new()
                    };

                    for predecessor in incoming {
                        next.retain(|dominator| dominators[predecessor].contains(dominator));
                    }

                    next.insert(index);

                    if next != dominators[index] {
                        dominators[index] = next;
                        changed = true;
                    }
                }

                if !changed {
                    break;
                }
            }
        }

        for (name, use_block, use_instruction) in uses {
            let Some(&(definition_block, definition_instruction)) = definitions.get(name) else {
                return Err(format!(
                    "SIR verification: temporary '{}' is used but never defined in function '{}'",
                    name, function.name
                ));
            };

            if definition_block == use_block {
                if definition_instruction >= use_instruction {
                    return Err(format!(
                        "SIR verification: temporary '{}' is used before its definition in block '{}' of function '{}'",
                        name, function.blocks[use_block].name, function.name
                    ));
                }
            } else if !dominators[use_block].contains(&definition_block) {
                return Err(format!(
                    "SIR verification: definition of temporary '{}' does not dominate its use in block '{}' of function '{}'",
                    name, function.blocks[use_block].name, function.name
                ));
            }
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
            vec![
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Boolean(true),
                },
                Instruction::Branch {
                    condition: "%0".into(),
                    then_block: "then".into(),
                    else_block: "else".into(),
                },
            ],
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
                destination: "%0".into(),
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
            vec![
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Boolean(true),
                },
                Instruction::Branch {
                    condition: "%0".into(),
                    then_block: "present".into(),
                    else_block: "missing".into(),
                },
            ],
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
    fn accepts_temporary_defined_in_dominating_unreachable_block() {
        let entry = return_block("entry");
        let definition = block(
            "unreachable_definition",
            vec![
                Instruction::LoadConst {
                    destination: "%orphan".into(),
                    value: crate::sir::Value::Integer(7),
                },
                Instruction::Jump {
                    target: "unreachable_use".into(),
                },
            ],
        );
        let use_block = block(
            "unreachable_use",
            vec![Instruction::Return {
                value: Some("%orphan".into()),
            }],
        );

        let function = function(vec![entry, definition, use_block]);
        assert!(SirVerifier::verify_function(&function).is_ok());
    }

    #[test]
    fn rejects_temporary_not_dominating_unreachable_merge() {
        let entry = return_block("entry");
        let left = block(
            "unreachable_left",
            vec![
                Instruction::LoadConst {
                    destination: "%orphan".into(),
                    value: crate::sir::Value::Integer(7),
                },
                Instruction::Jump {
                    target: "unreachable_merge".into(),
                },
            ],
        );
        let right = block(
            "unreachable_right",
            vec![Instruction::Jump {
                target: "unreachable_merge".into(),
            }],
        );
        let merge = block(
            "unreachable_merge",
            vec![Instruction::Return {
                value: Some("%orphan".into()),
            }],
        );

        let function = function(vec![entry, left, right, merge]);
        let error = SirVerifier::verify_function(&function).unwrap_err();

        assert!(error.contains("does not dominate its use"));
    }

    #[test]
    fn rejects_temporary_use_from_separate_unreachable_component() {
        let entry = return_block("entry");
        let definition = block(
            "unreachable_definition",
            vec![
                Instruction::LoadConst {
                    destination: "%orphan".into(),
                    value: crate::sir::Value::Integer(7),
                },
                Instruction::Return { value: None },
            ],
        );
        let use_block = block(
            "unreachable_use",
            vec![Instruction::Return {
                value: Some("%orphan".into()),
            }],
        );

        let function = function(vec![entry, definition, use_block]);
        let error = SirVerifier::verify_function(&function).unwrap_err();

        assert!(error.contains("does not dominate its use"));
    }

    #[test]
    fn rejects_temporary_dominance_in_unreachable_multi_root_cycle() {
        let entry = return_block("entry");

        let first_root = block(
            "unreachable_root_a",
            vec![Instruction::Jump {
                target: "cycle_a".into(),
            }],
        );

        let second_root = block(
            "unreachable_root_b",
            vec![Instruction::Jump {
                target: "cycle_b".into(),
            }],
        );

        let cycle_a = block(
            "cycle_a",
            vec![
                Instruction::LoadConst {
                    destination: "%cycle_value".into(),
                    value: crate::sir::Value::Integer(7),
                },
                Instruction::Jump {
                    target: "cycle_b".into(),
                },
            ],
        );

        let cycle_b = block(
            "cycle_b",
            vec![
                Instruction::StoreVariable {
                    name: "x".into(),
                    source: "%cycle_value".into(),
                },
                Instruction::Jump {
                    target: "cycle_a".into(),
                },
            ],
        );

        let function = function(vec![entry, first_root, second_root, cycle_a, cycle_b]);

        let error = SirVerifier::verify_function(&function).unwrap_err();
        assert!(error.contains("does not dominate its use"));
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

    #[test]
    fn rejects_undefined_temporary() {
        let entry = block(
            "entry",
            vec![
                Instruction::StoreVariable {
                    name: "x".into(),
                    source: "%0".into(),
                },
                Instruction::Return { value: None },
            ],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("never defined"));
    }

    #[test]
    fn rejects_duplicate_temporary_definition() {
        let entry = block(
            "entry",
            vec![
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Integer(1),
                },
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Integer(2),
                },
                Instruction::Return { value: None },
            ],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("defined more than once"));
    }

    #[test]
    fn rejects_temporary_use_before_definition() {
        let entry = block(
            "entry",
            vec![
                Instruction::StoreVariable {
                    name: "x".into(),
                    source: "%0".into(),
                },
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Integer(1),
                },
                Instruction::Return { value: None },
            ],
        );

        let error = SirVerifier::verify_function(&function(vec![entry])).unwrap_err();
        assert!(error.contains("used before its definition"));
    }

    #[test]
    fn rejects_temporary_defined_in_only_one_branch() {
        let entry = block(
            "entry",
            vec![
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Boolean(true),
                },
                Instruction::Branch {
                    condition: "%0".into(),
                    then_block: "then".into(),
                    else_block: "else".into(),
                },
            ],
        );
        let then_block = block(
            "then",
            vec![
                Instruction::LoadConst {
                    destination: "%1".into(),
                    value: crate::sir::Value::Integer(42),
                },
                Instruction::Jump {
                    target: "merge".into(),
                },
            ],
        );
        let else_block = block(
            "else",
            vec![Instruction::Jump {
                target: "merge".into(),
            }],
        );
        let merge = block(
            "merge",
            vec![
                Instruction::StoreVariable {
                    name: "x".into(),
                    source: "%1".into(),
                },
                Instruction::Return { value: None },
            ],
        );

        let error =
            SirVerifier::verify_function(&function(vec![entry, then_block, else_block, merge]))
                .unwrap_err();
        assert!(error.contains("does not dominate"));
    }

    #[test]
    fn accepts_temporary_defined_in_dominating_block() {
        let entry = block(
            "entry",
            vec![
                Instruction::LoadConst {
                    destination: "%0".into(),
                    value: crate::sir::Value::Integer(42),
                },
                Instruction::Jump {
                    target: "body".into(),
                },
            ],
        );
        let body = block(
            "body",
            vec![
                Instruction::StoreVariable {
                    name: "x".into(),
                    source: "%0".into(),
                },
                Instruction::Return { value: None },
            ],
        );

        assert!(SirVerifier::verify_function(&function(vec![entry, body])).is_ok());
    }
}
