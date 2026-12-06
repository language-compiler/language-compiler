use crate::ast::{
    BinaryOperator, Expression, Function as AstFunction, Literal, Program, Statement, UnaryOperator,
};
use crate::sir::{Block, Function, Instruction, Module, Value};

pub struct SirBuilder {
    temp_counter: usize,
    block_counter: usize,
    loop_stack: Vec<LoopContext>,
}

struct LoopContext {
    continue_target: String,
    break_target: String,
}

impl SirBuilder {
    pub fn new() -> Self {
        Self {
            temp_counter: 0,
            block_counter: 0,
            loop_stack: Vec::new(),
        }
    }

    pub fn build_program(&mut self, program: &Program) -> Result<Module, String> {
        let mut module = Module::new(program.name.clone());

        for function in &program.functions {
            module.add_function(self.build_function(function)?);
        }

        Ok(module)
    }

    fn build_function(&mut self, function: &AstFunction) -> Result<Function, String> {
        self.temp_counter = 0;
        self.block_counter = 0;
        self.loop_stack.clear();

        let entry = Block::new("entry");
        let mut generated = Vec::new();

        let mut final_block =
            self.lower_statements(&function.body.statements, entry, &mut generated)?;

        if !Self::is_terminated(&final_block) {
            final_block.push(Instruction::Return { value: None });
        }

        let mut result = Function::new(function.name.clone(), function.parameters.clone());

        // Blocks already split from the entry are stored in generated.
        // The final continuation is appended last.
        for block in generated {
            result.add_block(block);
        }
        result.add_block(final_block);

        Ok(result)
    }

    fn lower_statements(
        &mut self,
        statements: &[Statement],
        mut current: Block,
        generated: &mut Vec<Block>,
    ) -> Result<Block, String> {
        for statement in statements {
            if Self::is_terminated(&current) {
                return Err(format!(
                    "unreachable statement after terminator in block '{}'",
                    current.name
                ));
            }

            match statement {
                Statement::Let { name, value } | Statement::Assign { name, value } => {
                    let source = self.build_expression(value, &mut current)?;
                    current.push(Instruction::StoreVariable {
                        name: name.clone(),
                        source,
                    });
                }

                Statement::Expression(expression) => {
                    self.build_expression(expression, &mut current)?;
                }

                Statement::Return(expression) => {
                    let value = self.build_expression(expression, &mut current)?;
                    current.push(Instruction::Return { value: Some(value) });
                }

                Statement::If {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let condition_value = self.build_expression(condition, &mut current)?;

                    let then_name = self.new_block_name("if.then");
                    let merge_name = self.new_block_name("if.merge");

                    let else_name = if else_block.is_some() {
                        self.new_block_name("if.else")
                    } else {
                        merge_name.clone()
                    };

                    current.push(Instruction::Branch {
                        condition: condition_value,
                        then_block: then_name.clone(),
                        else_block: else_name.clone(),
                    });

                    // Preserve the block containing the branch terminator.
                    generated.push(current);

                    let then_start = Block::new(then_name);
                    let mut then_end =
                        self.lower_statements(&then_block.statements, then_start, generated)?;

                    if !Self::is_terminated(&then_end) {
                        then_end.push(Instruction::Jump {
                            target: merge_name.clone(),
                        });
                    }
                    generated.push(then_end);

                    if let Some(else_ast) = else_block {
                        let else_start = Block::new(else_name);
                        let mut else_end =
                            self.lower_statements(&else_ast.statements, else_start, generated)?;

                        if !Self::is_terminated(&else_end) {
                            else_end.push(Instruction::Jump {
                                target: merge_name.clone(),
                            });
                        }
                        generated.push(else_end);
                    }

                    current = Block::new(merge_name);
                }

                Statement::While { condition, body } => {
                    let condition_name = self.new_block_name("while.cond");
                    let body_name = self.new_block_name("while.body");
                    let exit_name = self.new_block_name("while.exit");

                    current.push(Instruction::Jump {
                        target: condition_name.clone(),
                    });
                    generated.push(current);

                    let mut condition_block = Block::new(condition_name.clone());
                    let condition_value = self.build_expression(condition, &mut condition_block)?;

                    condition_block.push(Instruction::Branch {
                        condition: condition_value,
                        then_block: body_name.clone(),
                        else_block: exit_name.clone(),
                    });
                    generated.push(condition_block);

                    self.loop_stack.push(LoopContext {
                        continue_target: condition_name.clone(),
                        break_target: exit_name.clone(),
                    });

                    let body_start = Block::new(body_name);
                    let mut body_end =
                        self.lower_statements(&body.statements, body_start, generated)?;

                    self.loop_stack.pop();

                    if !Self::is_terminated(&body_end) {
                        body_end.push(Instruction::Jump {
                            target: condition_name,
                        });
                    }
                    generated.push(body_end);

                    current = Block::new(exit_name);
                }

                Statement::Loop { body } => {
                    let body_name = self.new_block_name("loop.body");
                    let exit_name = self.new_block_name("loop.exit");

                    current.push(Instruction::Jump {
                        target: body_name.clone(),
                    });
                    generated.push(current);

                    self.loop_stack.push(LoopContext {
                        continue_target: body_name.clone(),
                        break_target: exit_name.clone(),
                    });

                    let body_start = Block::new(body_name.clone());
                    let mut body_end =
                        self.lower_statements(&body.statements, body_start, generated)?;

                    self.loop_stack.pop();

                    if !Self::is_terminated(&body_end) {
                        body_end.push(Instruction::Jump { target: body_name });
                    }
                    generated.push(body_end);

                    current = Block::new(exit_name);
                }

                Statement::Break => {
                    let target = self
                        .loop_stack
                        .last()
                        .ok_or_else(|| "'break' used outside a loop".to_string())?
                        .break_target
                        .clone();

                    current.push(Instruction::Jump { target });
                }

                Statement::Continue => {
                    let target = self
                        .loop_stack
                        .last()
                        .ok_or_else(|| "'continue' used outside a loop".to_string())?
                        .continue_target
                        .clone();

                    current.push(Instruction::Jump { target });
                }
            }
        }

        Ok(current)
    }

    fn build_expression(
        &mut self,
        expression: &Expression,
        block: &mut Block,
    ) -> Result<String, String> {
        match expression {
            Expression::Literal(literal) => {
                let value = match literal {
                    Literal::Integer(value) => Value::Integer(*value),
                    Literal::Float(value) => Value::Float(*value),
                    Literal::String(value) => Value::String(value.clone()),
                    Literal::Boolean(value) => Value::Boolean(*value),
                };

                let destination = self.new_temp();
                block.push(Instruction::LoadConst {
                    destination: destination.clone(),
                    value,
                });

                Ok(destination)
            }

            Expression::Identifier(name) => {
                let destination = self.new_temp();
                block.push(Instruction::LoadVariable {
                    destination: destination.clone(),
                    name: name.clone(),
                });
                Ok(destination)
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left_value = self.build_expression(left, block)?;
                let right_value = self.build_expression(right, block)?;
                let destination = self.new_temp();

                let instruction = match operator {
                    BinaryOperator::Add => Instruction::Add {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Subtract => Instruction::Subtract {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Multiply => Instruction::Multiply {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Divide => Instruction::Divide {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Modulo => Instruction::Modulo {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Equal => Instruction::Equal {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::NotEqual => Instruction::NotEqual {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Less => Instruction::Less {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::LessEqual => Instruction::LessEqual {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Greater => Instruction::Greater {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::GreaterEqual => Instruction::GreaterEqual {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::And => Instruction::And {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                    BinaryOperator::Or => Instruction::Or {
                        destination: destination.clone(),
                        left: left_value,
                        right: right_value,
                    },
                };

                block.push(instruction);
                Ok(destination)
            }

            Expression::Unary { operator, operand } => {
                let operand_value = self.build_expression(operand, block)?;
                let destination = self.new_temp();

                match operator {
                    UnaryOperator::Not => {
                        block.push(Instruction::Not {
                            destination: destination.clone(),
                            operand: operand_value,
                        });
                    }

                    UnaryOperator::Negate => {
                        block.push(Instruction::Negate {
                            destination: destination.clone(),
                            operand: operand_value,
                        });
                    }
                }

                Ok(destination)
            }

            Expression::Call { callee, arguments } => {
                let callee_name = match &**callee {
                    Expression::Identifier(name) => name.clone(),
                    _ => {
                        return Err(
                            "only direct identifier function calls are supported".to_string()
                        );
                    }
                };

                let mut argument_values = Vec::new();

                for argument in arguments {
                    argument_values.push(self.build_expression(argument, block)?);
                }

                let destination = self.new_temp();

                match callee_name.as_str() {
                    "typeof" => {
                        if argument_values.len() != 1 {
                            return Err("builtin 'typeof' expects exactly one argument".to_string());
                        }

                        let operand = argument_values.into_iter().next().unwrap();

                        block.push(Instruction::TypeOf {
                            destination: destination.clone(),
                            operand,
                        });
                    }
                    "len" => {
                        if argument_values.len() != 1 {
                            return Err("builtin 'len' expects exactly one argument".to_string());
                        }

                        let operand = argument_values.into_iter().next().unwrap();

                        block.push(Instruction::StringLength {
                            destination: destination.clone(),
                            operand,
                        });
                    }
                    "to_float" | "to_integer" => {
                        if argument_values.len() != 1 {
                            return Err(format!(
                                "builtin '{}' expects exactly one argument",
                                callee_name
                            ));
                        }

                        let operand = argument_values.into_iter().next().unwrap();

                        let instruction = if callee_name == "to_float" {
                            Instruction::ConvertToFloat {
                                destination: destination.clone(),
                                operand,
                            }
                        } else {
                            Instruction::ConvertToInteger {
                                destination: destination.clone(),
                                operand,
                            }
                        };

                        block.push(instruction);
                    }
                    _ => {
                        block.push(Instruction::Call {
                            destination: Some(destination.clone()),
                            callee: callee_name,
                            arguments: argument_values,
                        });
                    }
                }

                Ok(destination)
            }
        }
    }

    fn new_temp(&mut self) -> String {
        let name = format!("%{}", self.temp_counter);
        self.temp_counter += 1;
        name
    }

    fn new_block_name(&mut self, prefix: &str) -> String {
        let name = format!("{}.{}", prefix, self.block_counter);
        self.block_counter += 1;
        name
    }

    fn is_terminated(block: &Block) -> bool {
        matches!(
            block.instructions.last(),
            Some(Instruction::Jump { .. })
                | Some(Instruction::Branch { .. })
                | Some(Instruction::Return { .. })
        )
    }
}

impl Default for SirBuilder {
    fn default() -> Self {
        Self::new()
    }
}
