use crate::sir::{Instruction, Module, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct CGenerator;

impl CGenerator {
    pub fn generate(module: &Module) -> Result<String, String> {
        crate::sir::SirVerifier::verify_module(module)?;
        if !module.functions.iter().any(|f| f.name == "main") {
            return Err("Native build requires a main() function".into());
        }

        let mut output = String::from(
            r#"#include <stdint.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <limits.h>
#include <math.h>

typedef enum {
    V_NULL, V_INT, V_FLOAT, V_BOOL, V_CHAR, V_STRING
} ValueKind;

typedef struct {
    ValueKind kind;
    union {
        int64_t i;
        double f;
        bool b;
        uint32_t c;
        const char *s;
    } as;
} Value;

static Value v_int(int64_t x) {
    Value v = { .kind = V_INT }; v.as.i = x; return v;
}
static Value v_float(double x) {
    Value v = { .kind = V_FLOAT }; v.as.f = x; return v;
}
static Value v_bool(bool x) {
    Value v = { .kind = V_BOOL }; v.as.b = x; return v;
}
static Value v_char(uint32_t x) {
    Value v = { .kind = V_CHAR }; v.as.c = x; return v;
}
static Value v_string(const char *x) {
    Value v = { .kind = V_STRING }; v.as.s = x; return v;
}
static Value v_null(void) {
    Value v = { .kind = V_NULL }; return v;
}

static void runtime_error(const char *message) {
    fprintf(stderr, "Runtime error: %s\n", message);
    exit(1);
}

static Value value_type_name(Value value) {
    switch (value.kind) {
        case V_INT:    return v_string("integer");
        case V_FLOAT:  return v_string("float");
        case V_BOOL:   return v_string("boolean");
        case V_CHAR:   return v_string("character");
        case V_STRING: return v_string("string");
        case V_NULL:   return v_string("null");
        default:       runtime_error("typeof received an invalid runtime value");
    }
    return v_null();
}

static Value string_length(Value value) {
    if (value.kind != V_STRING)
        runtime_error("len expects string");

    const unsigned char *cursor = (const unsigned char *)value.as.s;
    uint64_t count = 0;

    while (*cursor != '\0') {
        if ((*cursor & 0xC0) != 0x80) {
            if (count >= (uint64_t)INT64_MAX)
                runtime_error("String length exceeds the integer range");
            count++;
        }
        cursor++;
    }

    return v_int((int64_t)count);
}

typedef struct StringAllocation {
    char *data;
    struct StringAllocation *next;
} StringAllocation;

static StringAllocation *string_allocations = NULL;

static Value concat_strings(const char *left, const char *right) {
    size_t left_length = strlen(left);
    size_t right_length = strlen(right);

    if (left_length == SIZE_MAX ||
        right_length > SIZE_MAX - left_length - 1) {
        runtime_error("String concatenation size overflow");
    }

    char *buffer = malloc(left_length + right_length + 1);
    if (buffer == NULL) {
        runtime_error("Out of memory during string concatenation");
    }

    memcpy(buffer, left, left_length);
    memcpy(buffer + left_length, right, right_length + 1);

    StringAllocation *allocation = malloc(sizeof(StringAllocation));
    if (allocation == NULL) {
        free(buffer);
        runtime_error("Out of memory tracking concatenated string");
    }

    allocation->data = buffer;
    allocation->next = string_allocations;
    string_allocations = allocation;

    return v_string(buffer);
}

static void free_string_allocations(void) {
    StringAllocation *allocation = string_allocations;

    while (allocation != NULL) {
        StringAllocation *next = allocation->next;
        free(allocation->data);
        free(allocation);
        allocation = next;
    }

    string_allocations = NULL;
}

static int64_t require_int(Value v) {
    if (v.kind != V_INT) runtime_error("Expected integer");
    return v.as.i;
}

static bool require_bool(Value v) {
    if (v.kind != V_BOOL) runtime_error("Expected boolean");
    return v.as.b;
}

static bool truthy(Value v) {
    if (v.kind == V_BOOL) return v.as.b;
    if (v.kind == V_INT) return v.as.i != 0;
    runtime_error("Condition must be boolean or integer");
    return false;
}

static Value arithmetic(int op, Value a, Value b) {
    if (op == 0 && a.kind == V_STRING && b.kind == V_STRING) {
        return concat_strings(a.as.s, b.as.s);
    }

    if (a.kind == V_FLOAT && b.kind == V_FLOAT) {
        double x = a.as.f;
        double y = b.as.f;
        double result = 0.0;

        if (!isfinite(x) || !isfinite(y))
            runtime_error("Non-finite floating-point arithmetic operand");

        switch (op) {
            case 0: result = x + y; break;
            case 1: result = x - y; break;
            case 2: result = x * y; break;
            case 3:
                if (y == 0.0) runtime_error("Division by zero");
                result = x / y;
                break;
            case 4:
                if (y == 0.0) runtime_error("Modulo by zero");
                result = fmod(x, y);
                break;
            default:
                runtime_error("Unknown arithmetic operation");
        }

        if (!isfinite(result))
            runtime_error("Non-finite floating-point arithmetic result");

        return v_float(result);
    }

    if (a.kind != V_INT || b.kind != V_INT)
        runtime_error("Arithmetic operands must have matching numeric types");

    int64_t x = require_int(a), y = require_int(b), result = 0;

    switch (op) {
        case 0:
            if (__builtin_add_overflow(x, y, &result))
                runtime_error("Integer addition overflow");
            break;
        case 1:
            if (__builtin_sub_overflow(x, y, &result))
                runtime_error("Integer subtraction overflow");
            break;
        case 2:
            if (__builtin_mul_overflow(x, y, &result))
                runtime_error("Integer multiplication overflow");
            break;
        case 3:
            if (y == 0) runtime_error("Division by zero");
            if (x == INT64_MIN && y == -1)
                runtime_error("Integer division overflow");
            result = x / y;
            break;
        case 4:
            if (y == 0) runtime_error("Modulo by zero");
            if (x == INT64_MIN && y == -1)
                result = 0;
            else
                result = x % y;
            break;
        default:
            runtime_error("Unknown arithmetic operation");
    }

    return v_int(result);
}

static Value negate_value(Value value) {
    if (value.kind == V_INT) {
        if (value.as.i == INT64_MIN)
            runtime_error("Integer overflow during negation");
        return v_int(-value.as.i);
    }

    if (value.kind == V_FLOAT) {
        if (!isfinite(value.as.f))
            runtime_error("Non-finite floating-point operand during negation");

        double result = -value.as.f;
        if (!isfinite(result))
            runtime_error("Non-finite floating-point result during negation");

        return v_float(result);
    }

    runtime_error("Cannot negate non-numeric value");
    return v_null();
}

static Value convert_to_float(Value value) {
    if (value.kind != V_INT)
        runtime_error("to_float expects integer");

    return v_float((double)value.as.i);
}

static Value convert_to_integer(Value value) {
    if (value.kind != V_FLOAT)
        runtime_error("to_integer expects float");

    if (!isfinite(value.as.f))
        runtime_error("to_integer requires a finite float");

    double truncated = trunc(value.as.f);

    // -2^63 is valid; +2^63 is the exclusive upper bound.
    if (truncated < -9223372036854775808.0 ||
        truncated >= 9223372036854775808.0)
        runtime_error("to_integer result is outside the i64 range");

    return v_int((int64_t)truncated);
}

static bool equal_values(Value a, Value b) {
    if (a.kind != b.kind) return false;
    switch (a.kind) {
        case V_NULL: return true;
        case V_INT: return a.as.i == b.as.i;
        case V_FLOAT: return a.as.f == b.as.f;
        case V_BOOL: return a.as.b == b.as.b;
        case V_CHAR: return a.as.c == b.as.c;
        case V_STRING: return strcmp(a.as.s, b.as.s) == 0;
    }
    return false;
}

static Value compare_values(int op, Value a, Value b) {
    if (op == 0) return v_bool(equal_values(a, b));
    if (op == 1) return v_bool(!equal_values(a, b));

    if (a.kind == V_FLOAT && b.kind == V_FLOAT) {
        double x = a.as.f;
        double y = b.as.f;

        if (isnan(x) || isnan(y))
            runtime_error("Cannot order NaN");

        switch (op) {
            case 2: return v_bool(x < y);
            case 3: return v_bool(x <= y);
            case 4: return v_bool(x > y);
            case 5: return v_bool(x >= y);
            default: runtime_error("Unknown comparison operation");
        }
        return v_bool(false);
    }

    if (a.kind != V_INT || b.kind != V_INT)
        runtime_error("Comparison operands must have matching numeric types");

    int64_t x = require_int(a), y = require_int(b);
    switch (op) {
        case 2: return v_bool(x < y);
        case 3: return v_bool(x <= y);
        case 4: return v_bool(x > y);
        case 5: return v_bool(x >= y);
        default: runtime_error("Unknown comparison operation");
    }
    return v_bool(false);
}

static void print_float(double value) {
    if (isnan(value)) {
        printf("NaN");
        return;
    }

    if (isinf(value)) {
        printf("%s", signbit(value) ? "-inf" : "inf");
        return;
    }

    char buffer[64];

    for (int precision = 1; precision <= 17; precision++) {
        snprintf(buffer, sizeof(buffer), "%.*g", precision, value);

        char *end = NULL;
        double parsed = strtod(buffer, &end);

        if (end != buffer && *end == '\0' &&
            memcmp(&parsed, &value, sizeof(value)) == 0) {
            printf("%s", buffer);
            return;
        }
    }

    snprintf(buffer, sizeof(buffer), "%.17g", value);
    printf("%s", buffer);
}

static void print_value(Value v) {
    switch (v.kind) {
        case V_NULL: printf("null"); break;
        case V_INT: printf("%lld", (long long)v.as.i); break;
        case V_FLOAT: print_float(v.as.f); break;
        case V_BOOL: printf("%s", v.as.b ? "true" : "false"); break;
        case V_CHAR: putchar((int)v.as.c); break;
        case V_STRING: printf("%s", v.as.s); break;
    }
}

static void byngo_print(Value *args, size_t count) {
    for (size_t i = 0; i < count; i++) {
        if (i) putchar(' ');
        print_value(args[i]);
    }
    putchar('\n');
}

static Value byngo_input(void) {
    size_t capacity = 128;
    size_t length = 0;
    char *buffer = malloc(capacity);
    if (buffer == NULL)
        runtime_error("Out of memory while reading input");

    int character;
    while ((character = getchar()) != EOF && character != '\n') {
        if (length + 1 >= capacity) {
            if (capacity > SIZE_MAX / 2) {
                free(buffer);
                runtime_error("Input line is too large");
            }

            size_t new_capacity = capacity * 2;
            char *resized = realloc(buffer, new_capacity);
            if (resized == NULL) {
                free(buffer);
                runtime_error("Out of memory while reading input");
            }

            buffer = resized;
            capacity = new_capacity;
        }

        buffer[length++] = (char)character;
    }

    if (length > 0 && buffer[length - 1] == '\r')
        length--;

    buffer[length] = '\0';

    StringAllocation *allocation = malloc(sizeof(StringAllocation));
    if (allocation == NULL) {
        free(buffer);
        runtime_error("Out of memory tracking input string");
    }

    allocation->data = buffer;
    allocation->next = string_allocations;
    string_allocations = allocation;

    return v_string(buffer);
}

static Value byngo_panic(Value message) {
    if (message.kind != V_STRING)
        runtime_error("panic expects string");

    runtime_error(message.as.s);
    return v_null();
}

"#,
        );

        let main_function = module
            .functions
            .iter()
            .find(|function| function.name == "main")
            .ok_or("Missing main function")?;

        if !main_function.parameters.is_empty() {
            return Err("The main() function must not have parameters".into());
        }

        let main_index = module
            .functions
            .iter()
            .position(|function| function.name == "main")
            .ok_or("Missing main function")?;

        let function_indices: HashMap<String, (usize, usize)> = module
            .functions
            .iter()
            .enumerate()
            .map(|(index, function)| (function.name.clone(), (index, function.parameters.len())))
            .collect();

        // Emit prototypes first so forward calls and recursion work.
        for (index, function) in module.functions.iter().enumerate() {
            let parameters = function
                .parameters
                .iter()
                .enumerate()
                .map(|(parameter_index, _)| format!("Value p{}", parameter_index))
                .collect::<Vec<_>>();

            let signature = if parameters.is_empty() {
                "void".to_string()
            } else {
                parameters.join(", ")
            };

            output.push_str(&format!(
                "static Value byngo_fn_{}({});\n",
                index, signature
            ));
        }

        for (index, function) in module.functions.iter().enumerate() {
            output.push_str(&Self::generate_function(
                function,
                index,
                &function_indices,
            )?);
        }

        output.push_str(&format!(
            "\nint main(void) {{ (void)byngo_fn_{}(); free_string_allocations(); return 0; }}\n",
            main_index
        ));

        Ok(output)
    }

    fn c_string(value: &str) -> String {
        let mut result = String::from("\"");
        for byte in value.as_bytes() {
            match *byte {
                b'\\' => result.push_str("\\\\"),
                b'"' => result.push_str("\\\""),
                b'\n' => result.push_str("\\n"),
                b'\r' => result.push_str("\\r"),
                b'\t' => result.push_str("\\t"),
                32..=126 => result.push(*byte as char),
                byte => result.push_str(&format!("\\{:03o}", byte)),
            }
        }
        result.push('"');
        result
    }

    fn generate_function(
        function: &crate::sir::Function,
        function_index: usize,
        function_indices: &HashMap<String, (usize, usize)>,
    ) -> Result<String, String> {
        if function.blocks.is_empty() {
            return Err(format!("Function '{}' has no basic blocks", function.name));
        }

        let mut temps = BTreeSet::new();
        let mut variables = BTreeSet::new();

        // Parameters occupy ordinary local-variable slots.
        for parameter in &function.parameters {
            variables.insert(parameter.clone());
        }

        for block in &function.blocks {
            for instruction in &block.instructions {
                match instruction {
                    Instruction::LoadConst { destination, .. } => {
                        temps.insert(destination.clone());
                    }
                    Instruction::LoadVariable { destination, name } => {
                        temps.insert(destination.clone());
                        variables.insert(name.clone());
                    }
                    Instruction::StoreVariable { name, source } => {
                        variables.insert(name.clone());
                        temps.insert(source.clone());
                    }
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
                    } => {
                        temps.insert(destination.clone());
                        temps.insert(left.clone());
                        temps.insert(right.clone());
                    }
                    Instruction::Not {
                        destination,
                        operand,
                    } => {
                        temps.insert(destination.clone());
                        temps.insert(operand.clone());
                    }
                    Instruction::Negate {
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
                    } => {
                        temps.insert(destination.clone());
                        temps.insert(operand.clone());
                    }
                    Instruction::Call {
                        destination,
                        arguments,
                        ..
                    } => {
                        if let Some(destination) = destination {
                            temps.insert(destination.clone());
                        }
                        for argument in arguments {
                            temps.insert(argument.clone());
                        }
                    }
                    Instruction::Branch { condition, .. } => {
                        temps.insert(condition.clone());
                    }
                    Instruction::Return { value: Some(value) } => {
                        temps.insert(value.clone());
                    }
                    Instruction::Jump { .. } | Instruction::Return { value: None } => {}
                }
            }
        }

        let temp_ids: BTreeMap<String, usize> = temps
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, i))
            .collect();
        let variable_ids: BTreeMap<String, usize> = variables
            .into_iter()
            .enumerate()
            .map(|(i, name)| (name, i))
            .collect();

        let block_ids: BTreeMap<String, usize> = function
            .blocks
            .iter()
            .enumerate()
            .map(|(i, block)| (block.name.clone(), i))
            .collect();

        if !block_ids.contains_key("entry") {
            return Err(format!("Function '{}' has no entry block", function.name));
        }

        let parameters = function
            .parameters
            .iter()
            .enumerate()
            .map(|(index, _)| format!("Value p{}", index))
            .collect::<Vec<_>>();

        let signature = if parameters.is_empty() {
            "void".to_string()
        } else {
            parameters.join(", ")
        };

        let mut out = format!(
            "\nstatic Value byngo_fn_{}({}) {{\n",
            function_index, signature
        );

        out.push_str(&format!(
            "    Value t[{}] = {{0}};\n    Value v[{}] = {{0}};\n",
            temp_ids.len().max(1),
            variable_ids.len().max(1)
        ));

        // Copy incoming arguments into this function's local slots.
        for (parameter_index, parameter) in function.parameters.iter().enumerate() {
            let slot = variable_ids
                .get(parameter)
                .ok_or_else(|| format!("Missing local slot for parameter '{}'", parameter))?;

            out.push_str(&format!("    v[{}] = p{};\n", slot, parameter_index));
        }

        out.push_str(&format!("    goto bb_{};\n", block_ids["entry"]));

        for (block_index, block) in function.blocks.iter().enumerate() {
            out.push_str(&format!("\nbb_{}:\n", block_index));

            for instruction in &block.instructions {
                let t = |name: &str| -> Result<String, String> {
                    temp_ids
                        .get(name)
                        .map(|i| format!("t[{}]", i))
                        .ok_or_else(|| format!("Unknown temporary '{}'", name))
                };
                let v = |name: &str| -> Result<String, String> {
                    variable_ids
                        .get(name)
                        .map(|i| format!("v[{}]", i))
                        .ok_or_else(|| format!("Unknown variable '{}'", name))
                };
                let target = |name: &str| -> Result<usize, String> {
                    block_ids
                        .get(name)
                        .copied()
                        .ok_or_else(|| format!("Unknown block target '{}'", name))
                };

                let line = match instruction {
                    Instruction::LoadConst { destination, value } => {
                        let expression = match value {
                            Value::Integer(x) => format!("v_int(INT64_C({}))", x),
                            Value::Float(x) => {
                                let literal = if x.is_nan() {
                                    "NAN".to_string()
                                } else if *x == f64::INFINITY {
                                    "INFINITY".to_string()
                                } else if *x == f64::NEG_INFINITY {
                                    "-INFINITY".to_string()
                                } else {
                                    format!("{:.17e}", x)
                                };
                                format!("v_float({})", literal)
                            }
                            Value::Boolean(x) => format!("v_bool({})", x),
                            Value::Character(x) => format!("v_char({})", *x as u32),
                            Value::String(x) => format!("v_string({})", Self::c_string(x)),
                            Value::Null => "v_null()".into(),
                        };
                        format!("{} = {};", t(destination)?, expression)
                    }
                    Instruction::LoadVariable { destination, name } => {
                        format!("{} = {};", t(destination)?, v(name)?)
                    }
                    Instruction::StoreVariable { name, source } => {
                        format!("{} = {};", v(name)?, t(source)?)
                    }
                    Instruction::Add {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = arithmetic(0, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Subtract {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = arithmetic(1, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Multiply {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = arithmetic(2, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Divide {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = arithmetic(3, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Modulo {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = arithmetic(4, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Equal {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(0, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::NotEqual {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(1, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Less {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(2, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::LessEqual {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(3, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Greater {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(4, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::GreaterEqual {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = compare_values(5, {}, {});",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::And {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = v_bool(require_bool({}) && require_bool({}));",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Or {
                        destination,
                        left,
                        right,
                    } => {
                        format!(
                            "{} = v_bool(require_bool({}) || require_bool({}));",
                            t(destination)?,
                            t(left)?,
                            t(right)?
                        )
                    }
                    Instruction::Not {
                        destination,
                        operand,
                    } => {
                        format!(
                            "{} = v_bool(!require_bool({}));",
                            t(destination)?,
                            t(operand)?
                        )
                    }
                    Instruction::Negate {
                        destination,
                        operand,
                    } => {
                        format!("{} = negate_value({});", t(destination)?, t(operand)?)
                    }
                    Instruction::ConvertToFloat {
                        destination,
                        operand,
                    } => {
                        format!("{} = convert_to_float({});", t(destination)?, t(operand)?)
                    }
                    Instruction::ConvertToInteger {
                        destination,
                        operand,
                    } => {
                        format!("{} = convert_to_integer({});", t(destination)?, t(operand)?)
                    }
                    Instruction::StringLength {
                        destination,
                        operand,
                    } => {
                        format!("{} = string_length({});", t(destination)?, t(operand)?)
                    }
                    Instruction::TypeOf {
                        destination,
                        operand,
                    } => {
                        format!("{} = value_type_name({});", t(destination)?, t(operand)?)
                    }
                    Instruction::Call {
                        destination,
                        callee,
                        arguments,
                    } => {
                        let args = arguments
                            .iter()
                            .map(|argument| t(argument))
                            .collect::<Result<Vec<_>, _>>()?;

                        if callee == "print" || callee == "println" {
                            let call = if args.is_empty() {
                                "byngo_print(NULL, 0);".to_string()
                            } else {
                                format!(
                                    "byngo_print((Value[]){{ {} }}, {});",
                                    args.join(", "),
                                    args.len()
                                )
                            };

                            if let Some(destination) = destination {
                                format!("{} = v_null(); {}", t(destination)?, call)
                            } else {
                                call
                            }
                        } else if callee == "input" {
                            if !args.is_empty() {
                                return Err(format!(
                                    "Builtin 'input' expects no arguments, but received {}",
                                    args.len()
                                ));
                            }

                            let call = "byngo_input()".to_string();
                            if let Some(destination) = destination {
                                format!("{} = {};", t(destination)?, call)
                            } else {
                                format!("(void){};", call)
                            }
                        } else if callee == "panic" {
                            if args.len() != 1 {
                                return Err(format!(
                                    "Builtin 'panic' expects exactly one argument, but received {}",
                                    args.len()
                                ));
                            }

                            let call = format!("byngo_panic({})", args[0]);
                            if let Some(destination) = destination {
                                format!("{} = {};", t(destination)?, call)
                            } else {
                                format!("(void){};", call)
                            }
                        } else {
                            let (callee_index, expected_args) = function_indices
                                .get(callee)
                                .copied()
                                .ok_or_else(|| format!("Unknown native function '{}'", callee))?;

                            if args.len() != expected_args {
                                return Err(format!(
                                    "Function '{}' expects {} argument(s), but received {}",
                                    callee,
                                    expected_args,
                                    args.len()
                                ));
                            }

                            let call = format!("byngo_fn_{}({})", callee_index, args.join(", "));

                            if let Some(destination) = destination {
                                format!("{} = {};", t(destination)?, call)
                            } else {
                                format!("(void){};", call)
                            }
                        }
                    }
                    Instruction::Jump { target: name } => {
                        format!("goto bb_{};", target(name)?)
                    }
                    Instruction::Branch {
                        condition,
                        then_block,
                        else_block,
                    } => {
                        format!(
                            "if (truthy({})) goto bb_{}; else goto bb_{};",
                            t(condition)?,
                            target(then_block)?,
                            target(else_block)?
                        )
                    }
                    Instruction::Return { value } => match value {
                        Some(value) => format!("return {};", t(value)?),
                        None => "return v_null();".into(),
                    },
                };

                out.push_str("    ");
                out.push_str(&line);
                out.push('\n');
            }
        }

        out.push_str("    return v_null();\n}\n");
        Ok(out)
    }
}

#[cfg(test)]
mod input_panic_builtin_tests {
    use super::CGenerator;
    use crate::sir::{Block, Function, Instruction, Module, Value};

    #[test]
    fn native_backend_emits_input_and_panic_runtime_calls() {
        let mut main = Function::new("main", vec![]);
        let mut entry = Block::new("entry");
        entry.push(Instruction::Call {
            destination: Some("line".into()),
            callee: "input".into(),
            arguments: vec![],
        });
        entry.push(Instruction::LoadConst {
            destination: "message".into(),
            value: Value::String("failure".into()),
        });
        entry.push(Instruction::Call {
            destination: None,
            callee: "panic".into(),
            arguments: vec!["message".into()],
        });
        entry.push(Instruction::Return { value: None });
        main.add_block(entry);

        let mut module = Module::new("native_builtin_test");
        module.add_function(main);

        let generated = CGenerator::generate(&module).expect("native code should generate");
        assert!(generated.contains("static Value byngo_input(void)"));
        assert!(generated.contains("static Value byngo_panic(Value message)"));
        assert!(generated.contains("= byngo_input();"));
        assert!(generated.contains("byngo_panic("));
    }
}
