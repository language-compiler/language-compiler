use std::collections::HashMap;

use crate::sir::{Block, Function, Instruction, Module, Value};

pub struct Interpreter {
    variables: HashMap<String, Value>,
    temporaries: HashMap<String, Value>,
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            temporaries: HashMap::new(),
        }
    }

    pub fn run_module(&mut self, module: &Module) -> Result<(), String> {
        self.variables.clear();
        self.temporaries.clear();

        let main = module
            .functions
            .iter()
            .find(|function| function.name == "main")
            .ok_or_else(|| "Runtime: main function not found".to_string())?;

        self.run_function(main)
    }

    fn run_function(&mut self, function: &Function) -> Result<(), String> {
        let mut current = String::from("entry");

        loop {
            let block = function
                .blocks
                .iter()
                .find(|block| block.name == current)
                .ok_or_else(|| {
                    format!(
                        "Runtime: block '{}' not found in function '{}'",
                        current, function.name
                    )
                })?;

            match self.run_block(block)? {
                Some(target) => current = target,
                None => return Ok(()),
            }
        }
    }

    fn run_block(&mut self, block: &Block) -> Result<Option<String>, String> {
        for instruction in &block.instructions {
            match instruction {
                Instruction::LoadConst { destination, value } => {
                    self.temporaries.insert(destination.clone(), value.clone());
                }

                Instruction::LoadVariable { destination, name } => {
                    let value = self.get_variable(name)?.clone();
                    self.temporaries.insert(destination.clone(), value);
                }

                Instruction::StoreVariable { name, source } => {
                    let value = self.get_temporary(source)?.clone();
                    self.variables.insert(name.clone(), value);
                }

                Instruction::Add {
                    destination,
                    left,
                    right,
                } => {
                    let result = self
                        .get_int(left)?
                        .checked_add(self.get_int(right)?)
                        .ok_or_else(|| "Runtime: integer overflow in addition".to_string())?;
                    self.store_integer(destination, result);
                }

                Instruction::Subtract {
                    destination,
                    left,
                    right,
                } => {
                    let result = self
                        .get_int(left)?
                        .checked_sub(self.get_int(right)?)
                        .ok_or_else(|| "Runtime: integer overflow in subtraction".to_string())?;
                    self.store_integer(destination, result);
                }

                Instruction::Multiply {
                    destination,
                    left,
                    right,
                } => {
                    let result = self
                        .get_int(left)?
                        .checked_mul(self.get_int(right)?)
                        .ok_or_else(|| "Runtime: integer overflow in multiplication".to_string())?;
                    self.store_integer(destination, result);
                }

                Instruction::Divide {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left)?;
                    let b = self.get_int(right)?;

                    if b == 0 {
                        return Err("Runtime: division by zero".to_string());
                    }

                    let result = a
                        .checked_div(b)
                        .ok_or_else(|| "Runtime: integer overflow in division".to_string())?;

                    self.store_integer(destination, result);
                }

                Instruction::Modulo {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_int(left)?;
                    let b = self.get_int(right)?;

                    if b == 0 {
                        return Err("Runtime: modulo by zero".to_string());
                    }

                    let result = a
                        .checked_rem(b)
                        .ok_or_else(|| "Runtime: integer overflow in modulo".to_string())?;

                    self.store_integer(destination, result);
                }

                Instruction::Equal {
                    destination,
                    left,
                    right,
                } => {
                    let result =
                        values_equal(self.get_temporary(left)?, self.get_temporary(right)?);

                    self.store_boolean(destination, result);
                }

                Instruction::NotEqual {
                    destination,
                    left,
                    right,
                } => {
                    let result =
                        !values_equal(self.get_temporary(left)?, self.get_temporary(right)?);

                    self.store_boolean(destination, result);
                }

                Instruction::Less {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_int(left)? < self.get_int(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::LessEqual {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_int(left)? <= self.get_int(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::Greater {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_int(left)? > self.get_int(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::GreaterEqual {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_int(left)? >= self.get_int(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::And {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_bool(left)? && self.get_bool(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::Or {
                    destination,
                    left,
                    right,
                } => {
                    let result = self.get_bool(left)? || self.get_bool(right)?;
                    self.store_boolean(destination, result);
                }

                Instruction::Not {
                    destination,
                    operand,
                } => {
                    let result = !self.get_bool(operand)?;
                    self.store_boolean(destination, result);
                }

                Instruction::Call {
                    destination,
                    callee,
                    arguments,
                } => {
                    match callee.as_str() {
                        "print" | "println" => {
                            let mut output = Vec::new();

                            for argument in arguments {
                                output.push(self.display_value(self.get_temporary(argument)?));
                            }

                            println!("{}", output.join(" "));
                        }

                        other => {
                            return Err(format!("Runtime: unsupported function call '{}'", other));
                        }
                    }

                    if let Some(destination) = destination {
                        self.temporaries.insert(destination.clone(), Value::Null);
                    }
                }

                Instruction::Jump { target } => {
                    return Ok(Some(target.clone()));
                }

                Instruction::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    if self.get_bool(condition)? {
                        return Ok(Some(then_block.clone()));
                    } else {
                        return Ok(Some(else_block.clone()));
                    }
                }

                Instruction::Return { value } => {
                    if let Some(value) = value {
                        // Validate that the returned temporary exists.
                        self.get_temporary(value)?;
                    }

                    return Ok(None);
                }
            }
        }

        Ok(None)
    }

    fn get_variable(&self, name: &str) -> Result<&Value, String> {
        self.variables
            .get(name)
            .ok_or_else(|| format!("Runtime: variable '{}' not found", name))
    }

    fn get_temporary(&self, name: &str) -> Result<&Value, String> {
        self.temporaries
            .get(name)
            .ok_or_else(|| format!("Runtime: temporary '{}' not found", name))
    }

    fn get_int(&self, name: &str) -> Result<i64, String> {
        match self.get_temporary(name)? {
            Value::Integer(value) => Ok(*value),
            other => Err(format!(
                "Runtime: expected integer in '{}', found {:?}",
                name, other
            )),
        }
    }

    fn get_bool(&self, name: &str) -> Result<bool, String> {
        match self.get_temporary(name)? {
            Value::Boolean(value) => Ok(*value),
            other => Err(format!(
                "Runtime: expected Boolean in '{}', found {:?}",
                name, other
            )),
        }
    }

    fn store_integer(&mut self, destination: &str, value: i64) {
        self.temporaries
            .insert(destination.to_string(), Value::Integer(value));
    }

    fn store_boolean(&mut self, destination: &str, value: bool) {
        self.temporaries
            .insert(destination.to_string(), Value::Boolean(value));
    }

    fn display_value(&self, value: &Value) -> String {
        match value {
            Value::Integer(value) => value.to_string(),
            Value::Float(value) => value.to_string(),
            Value::Boolean(value) => value.to_string(),
            Value::Character(value) => value.to_string(),
            Value::String(value) => value.clone(),
            Value::Null => "null".to_string(),
        }
    }
}

fn values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => a == b,
        (Value::Float(a), Value::Float(b)) => a == b,
        (Value::Boolean(a), Value::Boolean(b)) => a == b,
        (Value::Character(a), Value::Character(b)) => a == b,
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Null, Value::Null) => true,
        _ => false,
    }
}
