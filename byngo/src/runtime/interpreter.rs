use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt;
use std::io;

use crate::sir::{Block, Function, Instruction, Module, Value};

const MAX_CALL_DEPTH: usize = 256;

#[derive(Debug, Clone)]
pub struct RuntimeError {
    message: String,
}

impl RuntimeError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.message.starts_with("Runtime: ") {
            write!(f, "Runtime Error: {}", &self.message["Runtime: ".len()..])
        } else {
            write!(f, "Runtime Error: {}", self.message)
        }
    }
}

impl std::error::Error for RuntimeError {}

pub type RuntimeResult<T> = Result<T, RuntimeError>;

#[derive(Debug, Clone)]
enum Flow {
    Next,
    Jump(String),
    Return(Option<Value>),
}

#[derive(Clone, Copy)]
enum Arith {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

impl Arith {
    fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
            Self::Modulo => "%",
        }
    }
}

#[derive(Clone, Copy)]
enum Cmp {
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

pub struct Interpreter {
    variables: HashMap<String, Value>,
    temporaries: HashMap<String, Value>,
    output: Option<String>,
    input: Option<String>,
    input_offset: usize,
    step_limit: Option<u64>,
    steps: u64,
    depth: usize,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
            temporaries: HashMap::new(),
            output: None,
            input: None,
            input_offset: 0,
            step_limit: None,
            steps: 0,
            depth: 0,
        }
    }

    pub fn capturing() -> Self {
        let mut interpreter = Self::new();
        interpreter.output = Some(String::new());
        interpreter
    }

    pub fn with_input(mut self, input: impl Into<String>) -> Self {
        self.input = Some(input.into());
        self.input_offset = 0;
        self
    }

    pub fn with_step_limit(mut self, limit: u64) -> Self {
        self.step_limit = Some(limit);
        self
    }

    pub fn take_output(&mut self) -> String {
        self.output.as_mut().map(std::mem::take).unwrap_or_default()
    }

    /// Fallible compatibility entry point returning a structured runtime error.
    pub fn try_run_module(&mut self, module: &Module) -> RuntimeResult<()> {
        self.run_module(module).map_err(RuntimeError::new)
    }

    pub fn run_module(&mut self, module: &Module) -> Result<(), String> {
        crate::sir::SirVerifier::verify_module(module)?;
        self.variables.clear();
        self.temporaries.clear();
        self.steps = 0;
        self.depth = 0;

        let main = module
            .functions
            .iter()
            .find(|function| function.name == "main")
            .cloned()
            .ok_or_else(|| "Runtime: main function not found".to_string())?;

        if !main.parameters.is_empty() {
            return Err(format!(
                "Runtime: main expects no parameters, but declares {}",
                main.parameters.len()
            ));
        }

        self.run_function(module, &main, Vec::new())?;
        Ok(())
    }

    fn run_function(
        &mut self,
        module: &Module,
        function: &Function,
        arguments: Vec<Value>,
    ) -> Result<Option<Value>, String> {
        if arguments.len() != function.parameters.len() {
            return Err(format!(
                "Runtime: function '{}' expects {} argument(s), received {}",
                function.name,
                function.parameters.len(),
                arguments.len()
            ));
        }

        let mut blocks: HashMap<&str, &Block> = HashMap::new();

        for block in &function.blocks {
            if blocks.insert(block.name.as_str(), block).is_some() {
                return Err(format!(
                    "Runtime: duplicate block '{}' in function '{}'",
                    block.name, function.name
                ));
            }
        }

        let mut current = if blocks.contains_key("entry") {
            "entry".to_string()
        } else {
            function
                .blocks
                .first()
                .map(|block| block.name.clone())
                .ok_or_else(|| format!("Runtime: function '{}' has no blocks", function.name))?
        };

        for (parameter, argument) in function.parameters.iter().zip(arguments) {
            self.variables.insert(parameter.clone(), argument);
        }

        loop {
            let block = blocks.get(current.as_str()).copied().ok_or_else(|| {
                let mut names: Vec<&str> = blocks.keys().copied().collect();
                names.sort_unstable();

                format!(
                    "Runtime: block '{}' not found in function '{}' (available: {})",
                    current,
                    function.name,
                    names.join(", ")
                )
            })?;

            match self.run_block(module, block)? {
                Flow::Jump(target) => current = target,
                Flow::Return(value) => return Ok(value),
                Flow::Next => {
                    let is_last = function
                        .blocks
                        .last()
                        .map(|last| last.name == block.name)
                        .unwrap_or(false);

                    if is_last {
                        return Ok(None);
                    }

                    return Err(format!(
                        "Runtime: block '{}' in function '{}' ends without a terminator",
                        block.name, function.name
                    ));
                }
            }
        }
    }

    fn run_block(&mut self, module: &Module, block: &Block) -> Result<Flow, String> {
        for instruction in &block.instructions {
            self.tick()?;

            match instruction {
                Instruction::LoadConst { destination, value } => {
                    self.temporaries.insert(destination.clone(), value.clone());
                }

                Instruction::LoadVariable { destination, name } => {
                    let value =
                        self.variables.get(name).cloned().ok_or_else(|| {
                            format!("Runtime: variable '{}' is not defined", name)
                        })?;

                    self.temporaries.insert(destination.clone(), value);
                }

                Instruction::StoreVariable { name, source } => {
                    let value = self.temp(source)?.clone();
                    self.variables.insert(name.clone(), value);
                }

                Instruction::Add {
                    destination,
                    left,
                    right,
                } => {
                    self.arith(Arith::Add, destination, left, right)?;
                }
                Instruction::Subtract {
                    destination,
                    left,
                    right,
                } => {
                    self.arith(Arith::Subtract, destination, left, right)?;
                }
                Instruction::Multiply {
                    destination,
                    left,
                    right,
                } => {
                    self.arith(Arith::Multiply, destination, left, right)?;
                }
                Instruction::Divide {
                    destination,
                    left,
                    right,
                } => {
                    self.arith(Arith::Divide, destination, left, right)?;
                }
                Instruction::Modulo {
                    destination,
                    left,
                    right,
                } => {
                    self.arith(Arith::Modulo, destination, left, right)?;
                }

                Instruction::Equal {
                    destination,
                    left,
                    right,
                } => {
                    self.equality(false, destination, left, right)?;
                }
                Instruction::NotEqual {
                    destination,
                    left,
                    right,
                } => {
                    self.equality(true, destination, left, right)?;
                }
                Instruction::Less {
                    destination,
                    left,
                    right,
                } => {
                    self.compare(Cmp::Less, destination, left, right)?;
                }
                Instruction::LessEqual {
                    destination,
                    left,
                    right,
                } => {
                    self.compare(Cmp::LessEqual, destination, left, right)?;
                }
                Instruction::Greater {
                    destination,
                    left,
                    right,
                } => {
                    self.compare(Cmp::Greater, destination, left, right)?;
                }
                Instruction::GreaterEqual {
                    destination,
                    left,
                    right,
                } => {
                    self.compare(Cmp::GreaterEqual, destination, left, right)?;
                }

                Instruction::And {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_bool(left, "&&")?;
                    let b = self.get_bool(right, "&&")?;
                    self.temporaries
                        .insert(destination.clone(), Value::Boolean(a && b));
                }
                Instruction::Or {
                    destination,
                    left,
                    right,
                } => {
                    let a = self.get_bool(left, "||")?;
                    let b = self.get_bool(right, "||")?;
                    self.temporaries
                        .insert(destination.clone(), Value::Boolean(a || b));
                }
                Instruction::Not {
                    destination,
                    operand,
                } => {
                    let value = self.get_bool(operand, "!")?;
                    self.temporaries
                        .insert(destination.clone(), Value::Boolean(!value));
                }

                Instruction::Negate {
                    destination,
                    operand,
                } => {
                    let result = negate(self.temp(operand)?)?;
                    self.temporaries.insert(destination.clone(), result);
                }

                Instruction::ConvertToFloat {
                    destination,
                    operand,
                } => {
                    let result = convert_to_float(self.temp(operand)?)?;
                    self.temporaries.insert(destination.clone(), result);
                }

                Instruction::ConvertToInteger {
                    destination,
                    operand,
                } => {
                    let result = convert_to_integer(self.temp(operand)?)?;
                    self.temporaries.insert(destination.clone(), result);
                }

                Instruction::StringLength {
                    destination,
                    operand,
                } => {
                    let result = string_length(self.temp(operand)?)?;
                    self.temporaries.insert(destination.clone(), result);
                }

                Instruction::TypeOf {
                    destination,
                    operand,
                } => {
                    let result = Value::String(type_name(self.temp(operand)?).to_string());
                    self.temporaries.insert(destination.clone(), result);
                }

                Instruction::Call {
                    destination,
                    callee,
                    arguments,
                } => {
                    let mut values = Vec::with_capacity(arguments.len());

                    // Evaluate arguments in the caller's frame before entering
                    // the callee and replacing its local state.
                    for argument in arguments {
                        values.push(self.temp(argument)?.clone());
                    }

                    let result = match callee.as_str() {
                        "print" | "println" => {
                            self.builtin_print(&values);
                            Some(Value::Null)
                        }
                        "input" => {
                            if !values.is_empty() {
                                return Err(format!(
                                    "Runtime: input expects no arguments, received {}",
                                    values.len()
                                ));
                            }
                            Some(Value::String(self.builtin_input()?))
                        }
                        "panic" => {
                            if values.len() != 1 {
                                return Err(format!(
                                    "Runtime: panic expects exactly one argument, received {}",
                                    values.len()
                                ));
                            }
                            match &values[0] {
                                Value::String(message) => {
                                    return Err(format!("Runtime: {}", message));
                                }
                                other => {
                                    return Err(format!(
                                        "Runtime: panic expects string, received {}",
                                        type_name(other)
                                    ));
                                }
                            }
                        }
                        _ => Some(
                            self.call_user(module, callee, values)?
                                .unwrap_or(Value::Null),
                        ),
                    };

                    if let (Some(name), Some(value)) = (destination, result) {
                        self.temporaries.insert(name.clone(), value);
                    }
                }

                Instruction::Jump { target } => {
                    return Ok(Flow::Jump(target.clone()));
                }

                Instruction::Branch {
                    condition,
                    then_block,
                    else_block,
                } => {
                    let target = if self.get_bool(condition, "branch condition")? {
                        then_block
                    } else {
                        else_block
                    };

                    return Ok(Flow::Jump(target.clone()));
                }

                Instruction::Return { value } => {
                    let result = match value {
                        Some(name) => Some(self.temp(name)?.clone()),
                        None => None,
                    };

                    return Ok(Flow::Return(result));
                }
            }
        }

        Ok(Flow::Next)
    }

    fn call_user(
        &mut self,
        module: &Module,
        callee: &str,
        arguments: Vec<Value>,
    ) -> Result<Option<Value>, String> {
        let function = module
            .functions
            .iter()
            .find(|function| function.name == callee)
            .cloned()
            .ok_or_else(|| format!("Runtime: unknown function '{}'", callee))?;

        if arguments.len() != function.parameters.len() {
            return Err(format!(
                "Runtime: function '{}' expects {} argument(s), received {}",
                callee,
                function.parameters.len(),
                arguments.len()
            ));
        }

        if self.depth >= MAX_CALL_DEPTH {
            return Err(format!(
                "Runtime: call depth limit ({}) exceeded in '{}'",
                MAX_CALL_DEPTH, callee
            ));
        }

        // Each function receives its own variables and temporaries.
        // The caller's frame is restored whether the call succeeds or fails.
        let saved_variables = std::mem::take(&mut self.variables);
        let saved_temporaries = std::mem::take(&mut self.temporaries);

        self.depth += 1;
        let result = self.run_function(module, &function, arguments);
        self.depth -= 1;

        self.variables = saved_variables;
        self.temporaries = saved_temporaries;

        result
    }

    fn builtin_input(&mut self) -> Result<String, String> {
        if let Some(input) = &self.input {
            if self.input_offset >= input.len() {
                return Ok(String::new());
            }

            let remaining = &input[self.input_offset..];
            let end = remaining.find('\n').unwrap_or(remaining.len());
            let mut line = remaining[..end].to_string();
            self.input_offset += end + if end < remaining.len() { 1 } else { 0 };

            if line.ends_with('\r') {
                line.pop();
            }

            return Ok(line);
        }

        let mut line = String::new();
        io::stdin()
            .read_line(&mut line)
            .map_err(|error| format!("Runtime: failed to read input: {}", error))?;

        if line.ends_with('\n') {
            line.pop();
            if line.ends_with('\r') {
                line.pop();
            }
        }

        Ok(line)
    }

    fn builtin_print(&mut self, arguments: &[Value]) {
        let line = arguments
            .iter()
            .map(display_value)
            .collect::<Vec<_>>()
            .join(" ");

        match &mut self.output {
            Some(buffer) => {
                buffer.push_str(&line);
                buffer.push('\n');
            }
            None => println!("{line}"),
        }
    }

    fn tick(&mut self) -> Result<(), String> {
        self.steps = self.steps.saturating_add(1);

        if let Some(limit) = self.step_limit {
            if self.steps > limit {
                return Err(format!(
                    "Runtime: step limit of {} instructions exceeded",
                    limit
                ));
            }
        }

        Ok(())
    }

    fn temp(&self, name: &str) -> Result<&Value, String> {
        self.temporaries
            .get(name)
            .ok_or_else(|| format!("Runtime: temporary '{}' has no value", name))
    }

    fn get_bool(&self, name: &str, context: &str) -> Result<bool, String> {
        match self.temp(name)? {
            Value::Boolean(value) => Ok(*value),
            other => Err(format!(
                "Runtime: {} expects a boolean, found {}",
                context,
                type_name(other)
            )),
        }
    }

    fn arith(
        &mut self,
        op: Arith,
        destination: &str,
        left: &str,
        right: &str,
    ) -> Result<(), String> {
        let result = arithmetic(op, self.temp(left)?, self.temp(right)?)?;
        self.temporaries.insert(destination.to_string(), result);
        Ok(())
    }

    fn compare(
        &mut self,
        op: Cmp,
        destination: &str,
        left: &str,
        right: &str,
    ) -> Result<(), String> {
        let order = ordering(self.temp(left)?, self.temp(right)?)?;

        let result = match op {
            Cmp::Less => order == Ordering::Less,
            Cmp::LessEqual => order != Ordering::Greater,
            Cmp::Greater => order == Ordering::Greater,
            Cmp::GreaterEqual => order != Ordering::Less,
        };

        self.temporaries
            .insert(destination.to_string(), Value::Boolean(result));

        Ok(())
    }

    fn equality(
        &mut self,
        negate: bool,
        destination: &str,
        left: &str,
        right: &str,
    ) -> Result<(), String> {
        let equal = equals(self.temp(left)?, self.temp(right)?)?;

        self.temporaries
            .insert(destination.to_string(), Value::Boolean(equal != negate));

        Ok(())
    }
}

fn type_name(value: &Value) -> &'static str {
    match value {
        Value::Integer(_) => "integer",
        Value::Float(_) => "float",
        Value::Boolean(_) => "boolean",
        Value::Character(_) => "character",
        Value::String(_) => "string",
        Value::Null => "null",
    }
}

fn negate(value: &Value) -> Result<Value, String> {
    match value {
        Value::Integer(number) => number
            .checked_neg()
            .map(Value::Integer)
            .ok_or_else(|| "Runtime: integer overflow during negation".to_string()),

        Value::Float(number) => {
            if !number.is_finite() {
                return Err(
                    "Runtime: non-finite floating-point operand during negation".to_string()
                );
            }

            let result = -*number;

            if !result.is_finite() {
                return Err("Runtime: non-finite floating-point result during negation".to_string());
            }

            Ok(Value::Float(result))
        }

        other => Err(format!("Runtime: cannot negate {}", type_name(other))),
    }
}

fn convert_to_float(value: &Value) -> Result<Value, String> {
    match value {
        Value::Integer(number) => Ok(Value::Float(*number as f64)),
        other => Err(format!(
            "Runtime: to_float expects integer, received {}",
            type_name(other)
        )),
    }
}

fn convert_to_integer(value: &Value) -> Result<Value, String> {
    match value {
        Value::Float(number) => {
            if !number.is_finite() {
                return Err("Runtime: to_integer requires a finite float".to_string());
            }

            let truncated = number.trunc();
            const I64_LIMIT: f64 = 9_223_372_036_854_775_808.0;

            // The upper bound is exclusive because i64::MAX rounds to 2^63
            // when represented as f64. The lower bound -2^63 is inclusive.
            if truncated < -I64_LIMIT || truncated >= I64_LIMIT {
                return Err("Runtime: to_integer result is outside the i64 range".to_string());
            }

            Ok(Value::Integer(truncated as i64))
        }
        other => Err(format!(
            "Runtime: to_integer expects float, received {}",
            type_name(other)
        )),
    }
}

fn string_length(value: &Value) -> Result<Value, String> {
    match value {
        Value::String(value) => {
            let count = value.chars().count();
            let count = i64::try_from(count)
                .map_err(|_| "Runtime: string length exceeds the integer range".to_string())?;
            Ok(Value::Integer(count))
        }
        other => Err(format!(
            "Runtime: len expects string, received {}",
            type_name(other)
        )),
    }
}

fn arithmetic(op: Arith, a: &Value, b: &Value) -> Result<Value, String> {
    match (a, b) {
        (Value::String(x), Value::String(y)) if matches!(op, Arith::Add) => {
            Ok(Value::String(format!("{x}{y}")))
        }

        (Value::Integer(x), Value::Integer(y)) => {
            let result = match op {
                Arith::Add => x.checked_add(*y),
                Arith::Subtract => x.checked_sub(*y),
                Arith::Multiply => x.checked_mul(*y),
                Arith::Divide => {
                    if *y == 0 {
                        return Err("Runtime: division by zero".to_string());
                    }
                    x.checked_div(*y)
                }
                Arith::Modulo => {
                    if *y == 0 {
                        return Err("Runtime: modulo by zero".to_string());
                    }

                    if *x == i64::MIN && *y == -1 {
                        Some(0)
                    } else {
                        x.checked_rem(*y)
                    }
                }
            };

            result.map(Value::Integer).ok_or_else(|| {
                format!("Runtime: integer overflow in '{} {} {}'", x, op.symbol(), y)
            })
        }

        (Value::Float(x), Value::Float(y)) => {
            if !x.is_finite() || !y.is_finite() {
                return Err(format!(
                    "Runtime: non-finite floating-point operand in '{} {} {}'",
                    x,
                    op.symbol(),
                    y
                ));
            }

            if matches!(op, Arith::Divide | Arith::Modulo) && *y == 0.0 {
                return Err(format!("Runtime: {} by zero", op.symbol()));
            }

            let result = match op {
                Arith::Add => x + y,
                Arith::Subtract => x - y,
                Arith::Multiply => x * y,
                Arith::Divide => x / y,
                Arith::Modulo => x % y,
            };

            if !result.is_finite() {
                return Err(format!(
                    "Runtime: non-finite floating-point result in '{} {} {}'",
                    x,
                    op.symbol(),
                    y
                ));
            }

            Ok(Value::Float(result))
        }

        _ => Err(format!(
            "Runtime: cannot apply '{}' to {} and {}",
            op.symbol(),
            type_name(a),
            type_name(b)
        )),
    }
}

fn ordering(a: &Value, b: &Value) -> Result<Ordering, String> {
    match (a, b) {
        (Value::Integer(x), Value::Integer(y)) => Ok(x.cmp(y)),
        (Value::Float(x), Value::Float(y)) => x
            .partial_cmp(y)
            .ok_or_else(|| "Runtime: cannot order NaN".to_string()),
        (Value::Character(x), Value::Character(y)) => Ok(x.cmp(y)),
        (Value::String(x), Value::String(y)) => Ok(x.cmp(y)),
        _ => Err(format!(
            "Runtime: cannot order {} and {}",
            type_name(a),
            type_name(b)
        )),
    }
}

fn equals(a: &Value, b: &Value) -> Result<bool, String> {
    match (a, b) {
        (Value::Integer(x), Value::Integer(y)) => Ok(x == y),
        (Value::Float(x), Value::Float(y)) => Ok(x == y),
        (Value::Boolean(x), Value::Boolean(y)) => Ok(x == y),
        (Value::Character(x), Value::Character(y)) => Ok(x == y),
        (Value::String(x), Value::String(y)) => Ok(x == y),
        (Value::Null, Value::Null) => Ok(true),
        _ => Err(format!(
            "Runtime: cannot compare {} with {}",
            type_name(a),
            type_name(b)
        )),
    }
}

fn display_value(value: &Value) -> String {
    match value {
        Value::Integer(value) => value.to_string(),
        Value::Float(value) => value.to_string(),
        Value::Boolean(value) => value.to_string(),
        Value::Character(value) => value.to_string(),
        Value::String(value) => value.clone(),
        Value::Null => "null".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::Interpreter;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    fn make_block(name: &str, instructions: Vec<Instruction>) -> Block {
        let mut block = Block::new(name);
        for instruction in instructions {
            block.push(instruction);
        }
        block
    }

    fn make_function(name: &str, parameters: &[&str], blocks: Vec<Block>) -> Function {
        let mut function = Function::new(
            name,
            parameters
                .iter()
                .map(|parameter| (*parameter).to_string())
                .collect(),
        );

        for block in blocks {
            function.add_block(block);
        }

        function
    }

    fn run_and_capture(module: &Module) -> String {
        let mut interpreter = Interpreter::capturing();
        interpreter
            .run_module(module)
            .expect("module should execute");
        interpreter.take_output()
    }

    #[test]
    fn float_display_uses_shortest_round_trip_format() {
        assert_eq!(super::display_value(&Value::Float(42.0)), "42");
        assert_eq!(super::display_value(&Value::Float(3.14)), "3.14");
        assert_eq!(super::display_value(&Value::Float(-0.0)), "-0");
        assert_eq!(
            super::display_value(&Value::Float(1.2345678901234567)),
            "1.2345678901234567"
        );
    }

    #[test]
    fn function_receives_argument_and_returns_value() {
        let double = make_function(
            "double",
            &["x"],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadVariable {
                        destination: "x_value".into(),
                        name: "x".into(),
                    },
                    Instruction::LoadConst {
                        destination: "two".into(),
                        value: Value::Integer(2),
                    },
                    Instruction::Multiply {
                        destination: "result".into(),
                        left: "x_value".into(),
                        right: "two".into(),
                    },
                    Instruction::Return {
                        value: Some("result".into()),
                    },
                ],
            )],
        );

        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadConst {
                        destination: "argument".into(),
                        value: Value::Integer(21),
                    },
                    Instruction::Call {
                        destination: Some("answer".into()),
                        callee: "double".into(),
                        arguments: vec!["argument".into()],
                    },
                    Instruction::Call {
                        destination: None,
                        callee: "println".into(),
                        arguments: vec!["answer".into()],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("function_test");
        module.add_function(main);
        module.add_function(double);

        assert_eq!(run_and_capture(&module), "42\n");
    }

    #[test]
    fn nested_function_calls_return_correct_value() {
        let increment = make_function(
            "increment",
            &["x"],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadVariable {
                        destination: "x_value".into(),
                        name: "x".into(),
                    },
                    Instruction::LoadConst {
                        destination: "one".into(),
                        value: Value::Integer(1),
                    },
                    Instruction::Add {
                        destination: "result".into(),
                        left: "x_value".into(),
                        right: "one".into(),
                    },
                    Instruction::Return {
                        value: Some("result".into()),
                    },
                ],
            )],
        );

        let twice = make_function(
            "twice",
            &["x"],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadVariable {
                        destination: "input".into(),
                        name: "x".into(),
                    },
                    Instruction::Call {
                        destination: Some("first".into()),
                        callee: "increment".into(),
                        arguments: vec!["input".into()],
                    },
                    Instruction::Call {
                        destination: Some("second".into()),
                        callee: "increment".into(),
                        arguments: vec!["first".into()],
                    },
                    Instruction::Return {
                        value: Some("second".into()),
                    },
                ],
            )],
        );

        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadConst {
                        destination: "four".into(),
                        value: Value::Integer(4),
                    },
                    Instruction::Call {
                        destination: Some("answer".into()),
                        callee: "twice".into(),
                        arguments: vec!["four".into()],
                    },
                    Instruction::Call {
                        destination: None,
                        callee: "println".into(),
                        arguments: vec!["answer".into()],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("nested_calls");
        module.add_function(main);
        module.add_function(twice);
        module.add_function(increment);

        assert_eq!(run_and_capture(&module), "6\n");
    }

    #[test]
    fn called_function_does_not_overwrite_caller_frame() {
        let mutate = make_function(
            "mutate",
            &["value"],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadConst {
                        destination: "replacement".into(),
                        value: Value::Integer(99),
                    },
                    Instruction::StoreVariable {
                        name: "value".into(),
                        source: "replacement".into(),
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadConst {
                        destination: "ten".into(),
                        value: Value::Integer(10),
                    },
                    Instruction::StoreVariable {
                        name: "value".into(),
                        source: "ten".into(),
                    },
                    Instruction::Call {
                        destination: None,
                        callee: "mutate".into(),
                        arguments: vec!["ten".into()],
                    },
                    Instruction::LoadVariable {
                        destination: "after_call".into(),
                        name: "value".into(),
                    },
                    Instruction::Call {
                        destination: None,
                        callee: "println".into(),
                        arguments: vec!["after_call".into()],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("frame_isolation");
        module.add_function(main);
        module.add_function(mutate);

        assert_eq!(run_and_capture(&module), "10\n");
    }

    #[test]
    fn recursive_function_calls_work() {
        let countdown = make_function(
            "countdown",
            &["n"],
            vec![
                make_block(
                    "entry",
                    vec![
                        Instruction::LoadVariable {
                            destination: "current".into(),
                            name: "n".into(),
                        },
                        Instruction::LoadConst {
                            destination: "zero".into(),
                            value: Value::Integer(0),
                        },
                        Instruction::Greater {
                            destination: "positive".into(),
                            left: "current".into(),
                            right: "zero".into(),
                        },
                        Instruction::Branch {
                            condition: "positive".into(),
                            then_block: "recurse".into(),
                            else_block: "base".into(),
                        },
                    ],
                ),
                make_block(
                    "recurse",
                    vec![
                        Instruction::LoadConst {
                            destination: "one".into(),
                            value: Value::Integer(1),
                        },
                        Instruction::Subtract {
                            destination: "next".into(),
                            left: "current".into(),
                            right: "one".into(),
                        },
                        Instruction::Call {
                            destination: Some("recursive_result".into()),
                            callee: "countdown".into(),
                            arguments: vec!["next".into()],
                        },
                        Instruction::Return {
                            value: Some("recursive_result".into()),
                        },
                    ],
                ),
                make_block(
                    "base",
                    vec![Instruction::Return {
                        value: Some("current".into()),
                    }],
                ),
            ],
        );

        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadConst {
                        destination: "five".into(),
                        value: Value::Integer(5),
                    },
                    Instruction::Call {
                        destination: Some("answer".into()),
                        callee: "countdown".into(),
                        arguments: vec!["five".into()],
                    },
                    Instruction::Call {
                        destination: None,
                        callee: "println".into(),
                        arguments: vec!["answer".into()],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("recursion");
        module.add_function(main);
        module.add_function(countdown);

        assert_eq!(run_and_capture(&module), "0\n");
    }

    #[test]
    fn incorrect_function_argument_count_returns_error() {
        let identity = make_function(
            "identity",
            &["value"],
            vec![make_block(
                "entry",
                vec![
                    Instruction::LoadVariable {
                        destination: "identity_value".into(),
                        name: "value".into(),
                    },
                    Instruction::Return {
                        value: Some("identity_value".into()),
                    },
                ],
            )],
        );

        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::Call {
                        destination: None,
                        callee: "identity".into(),
                        arguments: vec![],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("arity_error");
        module.add_function(main);
        module.add_function(identity);

        let mut interpreter = Interpreter::capturing();
        let error = interpreter.run_module(&module).unwrap_err();

        assert!(error.contains("identity"), "Unexpected error: {error}");
        assert!(error.contains("argument"), "Unexpected error: {error}");
    }

    #[test]
    fn unknown_function_returns_error() {
        let main = make_function(
            "main",
            &[],
            vec![make_block(
                "entry",
                vec![
                    Instruction::Call {
                        destination: None,
                        callee: "missing_function".into(),
                        arguments: vec![],
                    },
                    Instruction::Return { value: None },
                ],
            )],
        );

        let mut module = Module::new("unknown_function");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing();
        let error = interpreter.run_module(&module).unwrap_err();

        assert!(
            error.contains("missing_function"),
            "Unexpected error: {error}"
        );
    }
}

#[cfg(test)]
mod arithmetic_hardening_tests {
    use super::{Arith, arithmetic, equals, ordering};
    use crate::sir::Value;

    #[test]
    fn string_addition_concatenates_values() {
        let result = arithmetic(
            Arith::Add,
            &Value::String("hello".into()),
            &Value::String(" world".into()),
        );

        assert!(matches!(result, Ok(Value::String(value)) if value == "hello world"));
    }

    #[test]
    fn string_addition_supports_empty_strings() {
        let result = arithmetic(
            Arith::Add,
            &Value::String(String::new()),
            &Value::String("byngo".into()),
        );

        assert!(matches!(result, Ok(Value::String(value)) if value == "byngo"));
    }

    #[test]
    fn string_addition_preserves_utf8() {
        let result = arithmetic(
            Arith::Add,
            &Value::String("こんにちは".into()),
            &Value::String(" 🌍".into()),
        );

        assert!(matches!(result, Ok(Value::String(value)) if value == "こんにちは 🌍"));
    }

    #[test]
    fn string_subtraction_is_rejected() {
        let result = arithmetic(
            Arith::Subtract,
            &Value::String("hello".into()),
            &Value::String("world".into()),
        );

        assert!(result.unwrap_err().contains("cannot apply"));
    }

    #[test]
    fn integer_addition_overflow_returns_error() {
        let result = arithmetic(Arith::Add, &Value::Integer(i64::MAX), &Value::Integer(1));

        assert!(result.unwrap_err().contains("overflow"));
    }

    #[test]
    fn integer_division_by_zero_returns_error() {
        let result = arithmetic(Arith::Divide, &Value::Integer(10), &Value::Integer(0));

        assert!(result.unwrap_err().contains("division by zero"));
    }

    #[test]
    fn integer_modulo_by_zero_returns_error() {
        let result = arithmetic(Arith::Modulo, &Value::Integer(10), &Value::Integer(0));

        assert!(result.unwrap_err().contains("modulo by zero"));
    }

    #[test]
    fn integer_minimum_modulo_negative_one_returns_zero() {
        let result = arithmetic(
            Arith::Modulo,
            &Value::Integer(i64::MIN),
            &Value::Integer(-1),
        );

        assert!(matches!(result, Ok(Value::Integer(0))));
    }

    #[test]
    fn floating_point_overflow_returns_error() {
        let result = arithmetic(Arith::Multiply, &Value::Float(f64::MAX), &Value::Float(2.0));

        assert!(result.is_err(), "Expected non-finite result to be rejected");
    }

    #[test]
    fn nan_cannot_be_ordered() {
        let result = ordering(&Value::Float(f64::NAN), &Value::Float(1.0));

        assert!(result.unwrap_err().contains("NaN"));
    }

    #[test]
    fn equality_rejects_incompatible_types() {
        let result = equals(&Value::Integer(1), &Value::String("1".to_string()));

        assert!(result.is_err());
    }

    #[test]
    fn nan_is_not_equal_to_itself() {
        let result = equals(&Value::Float(f64::NAN), &Value::Float(f64::NAN));

        assert_eq!(result, Ok(false));
    }

    #[test]
    fn positive_infinity_equals_itself() {
        let result = equals(&Value::Float(f64::INFINITY), &Value::Float(f64::INFINITY));

        assert_eq!(result, Ok(true));
    }

    #[test]
    fn positive_and_negative_infinity_are_not_equal() {
        let result = equals(
            &Value::Float(f64::INFINITY),
            &Value::Float(f64::NEG_INFINITY),
        );

        assert_eq!(result, Ok(false));
    }

    #[test]
    fn positive_and_negative_zero_are_equal() {
        let result = equals(&Value::Float(0.0), &Value::Float(-0.0));

        assert_eq!(result, Ok(true));
    }

    #[test]
    fn normal_float_addition_returns_float() {
        let result = arithmetic(Arith::Add, &Value::Float(1.5), &Value::Float(2.5));

        assert!(matches!(result, Ok(Value::Float(value)) if value == 4.0));
    }

    #[test]
    fn normal_float_division_returns_float() {
        let result = arithmetic(Arith::Divide, &Value::Float(9.0), &Value::Float(2.0));

        assert!(matches!(result, Ok(Value::Float(value)) if value == 4.5));
    }

    #[test]
    fn float_division_by_zero_returns_error() {
        let result = arithmetic(Arith::Divide, &Value::Float(10.0), &Value::Float(0.0));

        assert!(result.unwrap_err().contains("by zero"));
    }

    #[test]
    fn float_modulo_by_zero_returns_error() {
        let result = arithmetic(Arith::Modulo, &Value::Float(10.0), &Value::Float(0.0));

        assert!(result.unwrap_err().contains("by zero"));
    }

    #[test]
    fn nan_operand_cannot_produce_arithmetic_result() {
        let result = arithmetic(Arith::Add, &Value::Float(f64::NAN), &Value::Float(1.0));

        assert!(
            result
                .unwrap_err()
                .contains("non-finite floating-point operand")
        );
    }

    #[test]
    fn infinite_operand_cannot_produce_arithmetic_result() {
        let result = arithmetic(Arith::Add, &Value::Float(f64::INFINITY), &Value::Float(1.0));

        assert!(
            result
                .unwrap_err()
                .contains("non-finite floating-point operand")
        );
    }
}

#[cfg(test)]
mod negation_tests {
    use super::negate;
    use crate::runtime::Interpreter;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    #[test]
    fn integer_negation_returns_negative_integer() {
        assert!(matches!(
            negate(&Value::Integer(42)),
            Ok(Value::Integer(-42))
        ));
    }

    #[test]
    fn minimum_integer_negation_returns_overflow_error() {
        let result = negate(&Value::Integer(i64::MIN));
        assert!(result.unwrap_err().contains("overflow"));
    }

    #[test]
    fn float_negation_returns_negative_float() {
        assert!(matches!(
            negate(&Value::Float(3.14)),
            Ok(Value::Float(value)) if value == -3.14
        ));
    }

    #[test]
    fn float_negation_preserves_negative_zero() {
        let result = negate(&Value::Float(0.0)).unwrap();

        assert!(matches!(result, Value::Float(value) if value.is_sign_negative()));
    }

    #[test]
    fn non_finite_float_negation_returns_error() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let result = negate(&Value::Float(value));
            assert!(
                result.unwrap_err().contains("non-finite"),
                "Expected non-finite error for {value:?}"
            );
        }
    }

    #[test]
    fn boolean_negation_returns_type_error() {
        let result = negate(&Value::Boolean(true));
        assert!(result.unwrap_err().contains("cannot negate"));
    }

    #[test]
    fn negate_instruction_executes_float_negation() {
        let mut block = Block::new("entry");
        block.push(Instruction::LoadConst {
            destination: "positive".into(),
            value: Value::Float(3.14),
        });
        block.push(Instruction::Negate {
            destination: "negative".into(),
            operand: "positive".into(),
        });
        block.push(Instruction::Call {
            destination: None,
            callee: "println".into(),
            arguments: vec!["negative".into()],
        });
        block.push(Instruction::Return { value: None });

        let mut main = Function::new("main", vec![]);
        main.add_block(block);

        let mut module = Module::new("float_negation");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing();
        interpreter
            .run_module(&module)
            .expect("float negation instruction should execute");

        assert_eq!(interpreter.take_output(), "-3.14\n");
    }
}

#[cfg(test)]
mod numeric_conversion_tests {
    use super::{convert_to_float, convert_to_integer};
    use crate::sir::Value;

    #[test]
    fn integer_to_float_conversion_succeeds() {
        match convert_to_float(&Value::Integer(42)).unwrap() {
            Value::Float(value) => assert_eq!(value, 42.0),
            other => panic!("Expected Float, received {other:?}"),
        }
    }

    #[test]
    fn integer_to_float_uses_ieee754_rounding() {
        let converted = convert_to_float(&Value::Integer(i64::MAX)).unwrap();

        match converted {
            Value::Float(value) => {
                assert_eq!(value, 9_223_372_036_854_775_808.0);
            }
            other => panic!("Expected Float, received {other:?}"),
        }
    }

    #[test]
    fn float_to_integer_truncates_toward_zero() {
        match convert_to_integer(&Value::Float(3.9)).unwrap() {
            Value::Integer(value) => assert_eq!(value, 3),
            other => panic!("Expected Integer, received {other:?}"),
        }

        match convert_to_integer(&Value::Float(-3.9)).unwrap() {
            Value::Integer(value) => assert_eq!(value, -3),
            other => panic!("Expected Integer, received {other:?}"),
        }
    }

    #[test]
    fn float_to_integer_accepts_i64_lower_boundary() {
        match convert_to_integer(&Value::Float(-9_223_372_036_854_775_808.0)).unwrap() {
            Value::Integer(value) => assert_eq!(value, i64::MIN),
            other => panic!("Expected Integer, received {other:?}"),
        }
    }

    #[test]
    fn float_to_integer_rejects_i64_upper_boundary() {
        let error = convert_to_integer(&Value::Float(9_223_372_036_854_775_808.0)).unwrap_err();

        assert!(error.contains("outside the i64 range"));
    }

    #[test]
    fn float_to_integer_rejects_non_finite_values() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let error = convert_to_integer(&Value::Float(value)).unwrap_err();
            assert!(error.contains("finite float"));
        }
    }

    #[test]
    fn conversions_reject_wrong_runtime_types() {
        assert!(
            convert_to_float(&Value::Float(1.0))
                .unwrap_err()
                .contains("expects integer")
        );

        assert!(
            convert_to_integer(&Value::Integer(1))
                .unwrap_err()
                .contains("expects float")
        );
    }
}

#[cfg(test)]
mod string_length_tests {
    use super::string_length;
    use crate::sir::Value;

    #[test]
    fn string_length_counts_unicode_code_points() {
        let cases = [
            ("hello", 5),
            ("café", 4),
            ("こんにちは", 5),
            ("😊", 1),
            ("", 0),
            ("e\u{301}", 2),
        ];

        for (input, expected) in cases {
            assert!(
                matches!(string_length(&Value::String(input.to_string())).unwrap(),
                    Value::Integer(actual) if actual == expected),
                "unexpected length for {input:?}"
            );
        }
    }

    #[test]
    fn string_length_rejects_non_string_values() {
        assert!(string_length(&Value::Integer(5)).is_err());
        assert!(string_length(&Value::Boolean(true)).is_err());
    }
}

#[cfg(test)]
mod numeric_conversion_instruction_tests {
    use crate::runtime::interpreter::Interpreter;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    #[test]
    fn conversion_instructions_execute_through_interpreter() {
        let mut block = Block::new("entry");

        block.push(Instruction::LoadConst {
            destination: "integer_input".into(),
            value: Value::Integer(42),
        });
        block.push(Instruction::ConvertToFloat {
            destination: "float_result".into(),
            operand: "integer_input".into(),
        });
        block.push(Instruction::Call {
            destination: None,
            callee: "println".into(),
            arguments: vec!["float_result".into()],
        });

        block.push(Instruction::LoadConst {
            destination: "float_input".into(),
            value: Value::Float(-3.9),
        });
        block.push(Instruction::ConvertToInteger {
            destination: "integer_result".into(),
            operand: "float_input".into(),
        });
        block.push(Instruction::Call {
            destination: None,
            callee: "println".into(),
            arguments: vec!["integer_result".into()],
        });

        block.push(Instruction::Return { value: None });

        let mut main = Function::new("main", vec![]);
        main.add_block(block);

        let mut module = Module::new("numeric_conversion_instruction_test");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing();
        interpreter
            .run_module(&module)
            .expect("conversion instructions should execute");

        assert_eq!(interpreter.take_output(), "42\n-3\n");
    }
}

#[cfg(test)]
mod typeof_tests {
    use crate::runtime::Interpreter;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    #[test]
    fn typeof_instruction_reports_all_runtime_value_types() {
        let cases = [
            (Value::Integer(7), "integer"),
            (Value::Float(2.5), "float"),
            (Value::Boolean(true), "boolean"),
            (Value::Character('x'), "character"),
            (Value::String("hello".to_string()), "string"),
            (Value::Null, "null"),
        ];

        let mut block = Block::new("entry");

        for (index, (value, _)) in cases.iter().enumerate() {
            let input = format!("%input{index}");
            let result = format!("%type{index}");

            block.push(Instruction::LoadConst {
                destination: input.clone(),
                value: value.clone(),
            });
            block.push(Instruction::TypeOf {
                destination: result.clone(),
                operand: input,
            });
            block.push(Instruction::Call {
                destination: None,
                callee: "println".to_string(),
                arguments: vec![result],
            });
        }

        block.push(Instruction::Return { value: None });

        let mut main = Function::new("main", vec![]);
        main.add_block(block);

        let mut module = Module::new("typeof_runtime_types");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing();
        interpreter
            .run_module(&module)
            .expect("typeof should execute for every runtime value kind");

        let expected = cases
            .iter()
            .map(|(_, name)| format!("{name}\n"))
            .collect::<String>();

        assert_eq!(interpreter.take_output(), expected);
    }
}

#[cfg(test)]
mod input_panic_builtin_tests {
    use super::Interpreter;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    #[test]
    fn input_reads_a_line_and_returns_it_as_a_string() {
        let mut main = Function::new("main", vec![]);
        let mut entry = Block::new("entry");
        entry.push(Instruction::Call {
            destination: Some("line".into()),
            callee: "input".into(),
            arguments: vec![],
        });
        entry.push(Instruction::Call {
            destination: None,
            callee: "println".into(),
            arguments: vec!["line".into()],
        });
        entry.push(Instruction::Return { value: None });
        main.add_block(entry);

        let mut module = Module::new("input_builtin_test");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing().with_input("hello world\nsecond line\n");
        interpreter
            .run_module(&module)
            .expect("input should execute");
        assert_eq!(interpreter.take_output(), "hello world\n");
    }

    #[test]
    fn input_returns_empty_string_at_end_of_input() {
        let mut main = Function::new("main", vec![]);
        let mut entry = Block::new("entry");
        entry.push(Instruction::Call {
            destination: Some("line".into()),
            callee: "input".into(),
            arguments: vec![],
        });
        entry.push(Instruction::Call {
            destination: None,
            callee: "println".into(),
            arguments: vec!["line".into()],
        });
        entry.push(Instruction::Return { value: None });
        main.add_block(entry);

        let mut module = Module::new("empty_input_test");
        module.add_function(main);

        let mut interpreter = Interpreter::capturing().with_input("");
        interpreter
            .run_module(&module)
            .expect("EOF should return empty input");
        assert_eq!(interpreter.take_output(), "\n");
    }

    #[test]
    fn panic_returns_a_runtime_error_with_its_message() {
        let mut main = Function::new("main", vec![]);
        let mut entry = Block::new("entry");
        entry.push(Instruction::LoadConst {
            destination: "message".into(),
            value: Value::String("intentional failure".into()),
        });
        entry.push(Instruction::Call {
            destination: None,
            callee: "panic".into(),
            arguments: vec!["message".into()],
        });
        entry.push(Instruction::Return { value: None });
        main.add_block(entry);

        let mut module = Module::new("panic_builtin_test");
        module.add_function(main);

        let error = Interpreter::new().run_module(&module).unwrap_err();
        assert!(
            error.contains("intentional failure"),
            "unexpected error: {error}"
        );
    }
}
