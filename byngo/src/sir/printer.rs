use crate::sir::{Block, Function, Instruction, Module, Value};

pub struct Printer;

impl Printer {
    pub fn print(module: &Module) {
        println!("module {}", module.name);
        println!();

        for function in &module.functions {
            Self::print_function(function);
        }
    }

    fn print_function(function: &Function) {
        println!("function {}", function.name);
        println!();

        for block in &function.blocks {
            Self::print_block(block);
        }

        println!();
    }

    fn print_block(block: &Block) {
        println!("{}:", block.name);

        for instruction in &block.instructions {
            Self::print_instruction(instruction);
        }
    }

    fn print_instruction(instruction: &Instruction) {
        match instruction {
            Instruction::LoadConst { destination, value } => {
                println!("    {} = const {:?}", destination, value);
            }

            Instruction::LoadVariable { destination, name } => {
                println!("    {} = load {}", destination, name);
            }

            Instruction::StoreVariable { name, source } => {
                println!("    store {}, {}", name, source);
            }

            Instruction::Add {
                destination,
                left,
                right,
            } => {
                println!("    {} = add {}, {}", destination, left, right);
            }

            Instruction::Subtract {
                destination,
                left,
                right,
            } => {
                println!("    {} = sub {}, {}", destination, left, right);
            }

            Instruction::Multiply {
                destination,
                left,
                right,
            } => {
                println!("    {} = mul {}, {}", destination, left, right);
            }

            Instruction::Divide {
                destination,
                left,
                right,
            } => {
                println!("    {} = div {}, {}", destination, left, right);
            }

            Instruction::Modulo {
                destination,
                left,
                right,
            } => {
                println!("    {} = mod {}, {}", destination, left, right);
            }

            Instruction::Equal {
                destination,
                left,
                right,
            } => {
                println!("    {} = eq {}, {}", destination, left, right);
            }

            Instruction::NotEqual {
                destination,
                left,
                right,
            } => {
                println!("    {} = ne {}, {}", destination, left, right);
            }

            Instruction::Less {
                destination,
                left,
                right,
            } => {
                println!("    {} = lt {}, {}", destination, left, right);
            }

            Instruction::LessEqual {
                destination,
                left,
                right,
            } => {
                println!("    {} = le {}, {}", destination, left, right);
            }

            Instruction::Greater {
                destination,
                left,
                right,
            } => {
                println!("    {} = gt {}, {}", destination, left, right);
            }

            Instruction::GreaterEqual {
                destination,
                left,
                right,
            } => {
                println!("    {} = ge {}, {}", destination, left, right);
            }

            Instruction::And {
                destination,
                left,
                right,
            } => {
                println!("    {} = and {}, {}", destination, left, right);
            }

            Instruction::Or {
                destination,
                left,
                right,
            } => {
                println!("    {} = or {}, {}", destination, left, right);
            }

            Instruction::Not {
                destination,
                operand,
            } => {
                println!("    {} = not {}", destination, operand);
            }

            Instruction::Negate {
                destination,
                operand,
            } => {
                println!("    {} = negate {}", destination, operand);
            }

            Instruction::ConvertToFloat {
                destination,
                operand,
            } => {
                println!("    {} = convert_to_float {}", destination, operand);
            }

            Instruction::ConvertToInteger {
                destination,
                operand,
            } => {
                println!("    {} = convert_to_integer {}", destination, operand);
            }

            Instruction::StringLength {
                destination,
                operand,
            } => {
                println!("    {} = string_length {}", destination, operand);
            }

            Instruction::TypeOf {
                destination,
                operand,
            } => {
                println!("    {} = typeof {}", destination, operand);
            }

            Instruction::Call {
                destination,
                callee,
                arguments,
            } => {
                let args = arguments.join(", ");

                match destination {
                    Some(dest) => {
                        println!("    {} = call {}({})", dest, callee, args);
                    }

                    None => {
                        println!("    call {}({})", callee, args);
                    }
                }
            }

            Instruction::Jump { target } => {
                println!("    jump {}", target);
            }

            Instruction::Branch {
                condition,
                then_block,
                else_block,
            } => {
                println!("    branch {}, {}, {}", condition, then_block, else_block);
            }

            Instruction::Return { value } => match value {
                Some(v) => println!("    return {}", v),
                None => println!("    return"),
            },
        }
    }
}
