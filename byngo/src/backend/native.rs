use crate::backend::c::CGenerator;
use crate::sir::Module;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

pub struct NativeBackend;

impl NativeBackend {
    pub fn build(module: &Module, output: &Path) -> Result<(), String> {
        let c_source = CGenerator::generate(module)?;

        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let c_path = std::env::temp_dir().join(format!("byngo-{}-{}.c", std::process::id(), id));

        std::fs::write(&c_path, c_source)
            .map_err(|e| format!("Could not write generated C source: {}", e))?;

        let result = Command::new("gcc")
            .arg("-std=gnu11")
            .arg("-O2")
            .arg("-Wall")
            .arg("-Wextra")
            .arg(&c_path)
            .arg("-lm")
            .arg("-o")
            .arg(output)
            .output();

        let _ = std::fs::remove_file(&c_path);

        let result = result
            .map_err(|e| format!("Could not execute GCC. Is gcc installed and on PATH? {}", e))?;

        if !result.status.success() {
            return Err(format!(
                "GCC failed:\n{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::NativeBackend;
    use crate::sir::{Block, Function, Instruction, Module, Value};
    use std::process::Command;

    #[test]
    fn native_backend_executes_float_negation() {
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

        let mut module = Module::new("native_float_negation");
        module.add_function(main);

        let output_path = std::env::temp_dir().join(format!(
            "byngo-native-negation-test-{}-{}",
            std::process::id(),
            super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));

        let build_result = NativeBackend::build(&module, &output_path);

        if let Err(error) = build_result {
            let _ = std::fs::remove_file(&output_path);
            panic!("Native compilation failed: {error}");
        }

        let execution = Command::new(&output_path)
            .output()
            .expect("compiled native executable should run");

        let _ = std::fs::remove_file(&output_path);

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(String::from_utf8_lossy(&execution.stdout), "-3.14\n");
    }

    #[test]
    fn native_backend_executes_float_arithmetic_and_comparisons() {
        let mut block = Block::new("entry");

        block.push(Instruction::LoadConst {
            destination: "a".into(),
            value: Value::Float(7.5),
        });
        block.push(Instruction::LoadConst {
            destination: "b".into(),
            value: Value::Float(2.0),
        });

        let operations = vec![
            (
                "sum",
                Instruction::Add {
                    destination: "sum".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "difference",
                Instruction::Subtract {
                    destination: "difference".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "product",
                Instruction::Multiply {
                    destination: "product".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "quotient",
                Instruction::Divide {
                    destination: "quotient".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "remainder",
                Instruction::Modulo {
                    destination: "remainder".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "less",
                Instruction::Less {
                    destination: "less".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "less_equal",
                Instruction::LessEqual {
                    destination: "less_equal".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "greater",
                Instruction::Greater {
                    destination: "greater".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "greater_equal",
                Instruction::GreaterEqual {
                    destination: "greater_equal".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "equal",
                Instruction::Equal {
                    destination: "equal".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
            (
                "not_equal",
                Instruction::NotEqual {
                    destination: "not_equal".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ),
        ];

        for (_, instruction) in operations {
            block.push(instruction);
        }

        for name in [
            "sum",
            "difference",
            "product",
            "quotient",
            "remainder",
            "less",
            "less_equal",
            "greater",
            "greater_equal",
            "equal",
            "not_equal",
        ] {
            block.push(Instruction::Call {
                destination: None,
                callee: "println".into(),
                arguments: vec![name.into()],
            });
        }

        block.push(Instruction::Return { value: None });

        let mut main = Function::new("main", vec![]);
        main.add_block(block);

        let mut module = Module::new("native_float_arithmetic");
        module.add_function(main);

        let output_path = std::env::temp_dir().join(format!(
            "byngo-native-float-arithmetic-test-{}-{}",
            std::process::id(),
            super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));

        let build_result = NativeBackend::build(&module, &output_path);

        if let Err(error) = build_result {
            let _ = std::fs::remove_file(&output_path);
            panic!("Native compilation failed: {error}");
        }

        let execution = Command::new(&output_path)
            .output()
            .expect("compiled native executable should run");

        let _ = std::fs::remove_file(&output_path);

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(
            String::from_utf8_lossy(&execution.stdout),
            "9.5\n5.5\n15\n3.75\n1.5\nfalse\nfalse\ntrue\ntrue\nfalse\ntrue\n"
        );
    }

    #[test]
    fn native_typeof_reports_all_runtime_value_types() {
        let cases = [
            (Value::Integer(7), "integer"),
            (Value::Float(2.5), "float"),
            (Value::Boolean(true), "boolean"),
            (Value::Character('x'), "character"),
            (Value::String("hello".to_string()), "string"),
            (Value::Null, "null"),
        ];

        let mut instructions = Vec::new();

        for (index, (value, _)) in cases.iter().enumerate() {
            let input = format!("%input{index}");
            let result = format!("%type{index}");

            instructions.push(Instruction::LoadConst {
                destination: input.clone(),
                value: value.clone(),
            });
            instructions.push(Instruction::TypeOf {
                destination: result.clone(),
                operand: input,
            });
            instructions.push(Instruction::Call {
                destination: None,
                callee: "println".to_string(),
                arguments: vec![result],
            });
        }

        let execution = run_native_instructions("native_typeof_runtime_types", instructions);

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        let expected = cases
            .iter()
            .map(|(_, name)| format!("{name}\n"))
            .collect::<String>();

        assert_eq!(String::from_utf8_lossy(&execution.stdout), expected);
    }

    #[test]
    fn native_string_length_counts_unicode_code_points() {
        let mut instructions = Vec::new();

        let cases = [
            ("ascii", "hello"),
            ("accented", "café"),
            ("japanese", "こんにちは"),
            ("emoji", "😊"),
            ("empty", ""),
            ("combining", "e\u{301}"),
        ];

        for (name, value) in cases {
            let source = format!("{name}_value");
            let result = format!("{name}_length");

            instructions.push(Instruction::LoadConst {
                destination: source.clone(),
                value: Value::String(value.to_string()),
            });
            instructions.push(Instruction::StringLength {
                destination: result.clone(),
                operand: source,
            });
            instructions.push(Instruction::Call {
                destination: None,
                callee: "println".to_string(),
                arguments: vec![result],
            });
        }

        let execution = run_native_instructions("native_string_length_unicode", instructions);

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(
            String::from_utf8_lossy(&execution.stdout),
            "5\n4\n5\n1\n0\n2\n"
        );
    }

    #[test]
    fn native_string_length_rejects_non_string_values() {
        let execution = run_native_instructions(
            "native_string_length_rejects_integer",
            vec![
                Instruction::LoadConst {
                    destination: "not_a_string".to_string(),
                    value: Value::Integer(5),
                },
                Instruction::StringLength {
                    destination: "result".to_string(),
                    operand: "not_a_string".to_string(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "len expects string");
    }

    fn run_native_instructions(name: &str, instructions: Vec<Instruction>) -> std::process::Output {
        let mut block = Block::new("entry");

        for instruction in instructions {
            block.push(instruction);
        }

        block.push(Instruction::Return { value: None });

        let mut main = Function::new("main", vec![]);
        main.add_block(block);

        let mut module = Module::new(name);
        module.add_function(main);

        let output_path = std::env::temp_dir().join(format!(
            "byngo-native-error-test-{}-{}",
            std::process::id(),
            super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));

        NativeBackend::build(&module, &output_path)
            .unwrap_or_else(|error| panic!("Native compilation failed: {error}"));

        let execution = Command::new(&output_path)
            .output()
            .expect("compiled native executable should run");

        let _ = std::fs::remove_file(&output_path);
        execution
    }

    fn assert_native_runtime_error(execution: &std::process::Output, expected_message: &str) {
        assert!(
            !execution.status.success(),
            "Expected native execution to fail"
        );

        let stderr = String::from_utf8_lossy(&execution.stderr);
        assert!(
            stderr.contains(expected_message),
            "Expected stderr to contain {:?}, got: {}",
            expected_message,
            stderr
        );
    }

    #[test]
    fn native_to_integer_rejects_non_finite_float_values() {
        for (name, value) in [
            ("nan", Value::Float(f64::NAN)),
            ("positive_infinity", Value::Float(f64::INFINITY)),
            ("negative_infinity", Value::Float(f64::NEG_INFINITY)),
        ] {
            let execution = run_native_instructions(
                &format!("native_to_integer_rejects_{name}"),
                vec![
                    Instruction::LoadConst {
                        destination: "input".into(),
                        value,
                    },
                    Instruction::ConvertToInteger {
                        destination: "result".into(),
                        operand: "input".into(),
                    },
                ],
            );

            assert_native_runtime_error(&execution, "to_integer requires a finite float");
        }
    }

    #[test]
    fn native_to_float_rejects_float_runtime_operand() {
        let execution = run_native_instructions(
            "native_to_float_rejects_float_operand",
            vec![
                Instruction::LoadConst {
                    destination: "input".into(),
                    value: Value::Float(42.5),
                },
                Instruction::ConvertToFloat {
                    destination: "result".into(),
                    operand: "input".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "to_float expects integer");
    }

    #[test]
    fn native_to_integer_rejects_integer_runtime_operand() {
        let execution = run_native_instructions(
            "native_to_integer_rejects_integer_operand",
            vec![
                Instruction::LoadConst {
                    destination: "input".into(),
                    value: Value::Integer(42),
                },
                Instruction::ConvertToInteger {
                    destination: "result".into(),
                    operand: "input".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "to_integer expects float");
    }

    #[test]
    fn native_float_division_by_zero_returns_runtime_error() {
        let execution = run_native_instructions(
            "native_float_division_by_zero",
            vec![
                Instruction::LoadConst {
                    destination: "a".into(),
                    value: Value::Float(10.0),
                },
                Instruction::LoadConst {
                    destination: "b".into(),
                    value: Value::Float(0.0),
                },
                Instruction::Divide {
                    destination: "result".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "Division by zero");
    }

    #[test]
    fn native_float_modulo_by_zero_returns_runtime_error() {
        let execution = run_native_instructions(
            "native_float_modulo_by_zero",
            vec![
                Instruction::LoadConst {
                    destination: "a".into(),
                    value: Value::Float(10.0),
                },
                Instruction::LoadConst {
                    destination: "b".into(),
                    value: Value::Float(0.0),
                },
                Instruction::Modulo {
                    destination: "result".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "Modulo by zero");
    }

    #[test]
    fn native_float_overflow_returns_runtime_error() {
        let execution = run_native_instructions(
            "native_float_overflow",
            vec![
                Instruction::LoadConst {
                    destination: "a".into(),
                    value: Value::Float(f64::MAX),
                },
                Instruction::LoadConst {
                    destination: "b".into(),
                    value: Value::Float(f64::MAX),
                },
                Instruction::Add {
                    destination: "result".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "Non-finite floating-point arithmetic result");
    }

    #[test]
    fn native_non_finite_float_operand_returns_runtime_error() {
        let execution = run_native_instructions(
            "native_non_finite_float_operand",
            vec![
                Instruction::LoadConst {
                    destination: "a".into(),
                    value: Value::Float(f64::INFINITY),
                },
                Instruction::LoadConst {
                    destination: "b".into(),
                    value: Value::Float(1.0),
                },
                Instruction::Add {
                    destination: "result".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "Non-finite floating-point arithmetic operand");
    }

    #[test]
    fn native_float_equality_and_infinity_match_ieee754() {
        let execution = run_native_instructions(
            "native_float_ieee754_edges",
            vec![
                Instruction::LoadConst {
                    destination: "positive_zero".into(),
                    value: Value::Float(0.0),
                },
                Instruction::LoadConst {
                    destination: "negative_zero".into(),
                    value: Value::Float(-0.0),
                },
                Instruction::LoadConst {
                    destination: "positive_infinity".into(),
                    value: Value::Float(f64::INFINITY),
                },
                Instruction::LoadConst {
                    destination: "negative_infinity".into(),
                    value: Value::Float(f64::NEG_INFINITY),
                },
                Instruction::LoadConst {
                    destination: "nan".into(),
                    value: Value::Float(f64::NAN),
                },
                Instruction::Equal {
                    destination: "zero_equal".into(),
                    left: "positive_zero".into(),
                    right: "negative_zero".into(),
                },
                Instruction::Equal {
                    destination: "infinity_equal".into(),
                    left: "positive_infinity".into(),
                    right: "positive_infinity".into(),
                },
                Instruction::Equal {
                    destination: "nan_equal".into(),
                    left: "nan".into(),
                    right: "nan".into(),
                },
                Instruction::NotEqual {
                    destination: "infinities_differ".into(),
                    left: "positive_infinity".into(),
                    right: "negative_infinity".into(),
                },
                Instruction::Greater {
                    destination: "infinity_ordered".into(),
                    left: "positive_infinity".into(),
                    right: "negative_infinity".into(),
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["zero_equal".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["infinity_equal".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["nan_equal".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["infinities_differ".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["infinity_ordered".into()],
                },
            ],
        );

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(
            String::from_utf8_lossy(&execution.stdout),
            "true\ntrue\nfalse\ntrue\ntrue\n"
        );
    }

    #[test]
    fn native_backend_preserves_small_float_constants() {
        let execution = run_native_instructions(
            "native_small_float_constant",
            vec![
                Instruction::LoadConst {
                    destination: "tiny".into(),
                    value: Value::Float(1e-20),
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["tiny".into()],
                },
            ],
        );

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(String::from_utf8_lossy(&execution.stdout), "1e-20\n");
    }

    #[test]
    fn native_backend_uses_shortest_round_trip_float_formatting() {
        let execution = run_native_instructions(
            "native_shortest_float_formatting",
            vec![
                Instruction::LoadConst {
                    destination: "whole".into(),
                    value: Value::Float(42.0),
                },
                Instruction::LoadConst {
                    destination: "decimal".into(),
                    value: Value::Float(3.14),
                },
                Instruction::LoadConst {
                    destination: "negative_zero".into(),
                    value: Value::Float(-0.0),
                },
                Instruction::LoadConst {
                    destination: "precise".into(),
                    value: Value::Float(1.2345678901234567),
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["whole".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["decimal".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["negative_zero".into()],
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["precise".into()],
                },
            ],
        );

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(
            String::from_utf8_lossy(&execution.stdout),
            "42\n3.14\n-0\n1.2345678901234567\n"
        );
    }

    #[test]
    fn native_nan_ordering_returns_runtime_error() {
        let execution = run_native_instructions(
            "native_nan_ordering",
            vec![
                Instruction::LoadConst {
                    destination: "a".into(),
                    value: Value::Float(f64::NAN),
                },
                Instruction::LoadConst {
                    destination: "b".into(),
                    value: Value::Float(1.0),
                },
                Instruction::Less {
                    destination: "result".into(),
                    left: "a".into(),
                    right: "b".into(),
                },
            ],
        );

        assert_native_runtime_error(&execution, "Cannot order NaN");
    }

    #[test]
    fn native_backend_concatenates_strings_and_preserves_returned_values() {
        use crate::compiler::Compiler;

        let id = super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stem = format!("byngo-string-concat-{}-{}", std::process::id(), id);
        let source_path = std::env::temp_dir().join(format!("{stem}.s"));
        let output_path = std::env::temp_dir().join(&stem);

        let source = r#"
program StringConcatenation

function make_greeting() {
    let first = "hello"
    return first + " " + "world"
}

function main() {
    let greeting = make_greeting()
    println(greeting)
    println("" + "byngo")
    println("こんにちは" + " 🌍")
}
"#;

        let result = (|| -> Result<String, String> {
            std::fs::write(&source_path, source)
                .map_err(|error| format!("Could not write test source: {error}"))?;

            let module = Compiler::new()
                .compile_to_sir(source_path.to_str().unwrap())
                .map_err(|error| format!("Source compilation failed: {error:?}"))?;

            NativeBackend::build(&module, &output_path)?;

            let execution = Command::new(&output_path)
                .output()
                .map_err(|error| format!("Could not run native executable: {error}"))?;

            if !execution.status.success() {
                return Err(format!(
                    "Native executable failed:\n{}",
                    String::from_utf8_lossy(&execution.stderr)
                ));
            }

            Ok(String::from_utf8_lossy(&execution.stdout).into_owned())
        })();

        let _ = std::fs::remove_file(&source_path);
        let _ = std::fs::remove_file(&output_path);

        let stdout = result.unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(stdout, "hello world\nbyngo\nこんにちは 🌍\n");
    }

    #[test]
    fn native_backend_compiles_float_source_to_native_executable() {
        use crate::compiler::Compiler;

        let id = super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stem = format!("byngo-float-pipeline-{}-{}", std::process::id(), id);
        let source_path = std::env::temp_dir().join(format!("{stem}.s"));
        let output_path = std::env::temp_dir().join(&stem);

        let source = r#"
program FloatPipeline

function main() {
    let a = 7.5
    let b = 2.0

    println(a + b)
    println(-a)
    println(a > b)
}
"#;

        let result = (|| -> Result<String, String> {
            std::fs::write(&source_path, source)
                .map_err(|error| format!("Could not write test source: {error}"))?;

            let module = Compiler::new()
                .compile_to_sir(source_path.to_str().unwrap())
                .map_err(|error| format!("Source compilation failed: {error:?}"))?;

            NativeBackend::build(&module, &output_path)?;

            let execution = Command::new(&output_path)
                .output()
                .map_err(|error| format!("Could not run native executable: {error}"))?;

            if !execution.status.success() {
                return Err(format!(
                    "Native executable failed:\n{}",
                    String::from_utf8_lossy(&execution.stderr)
                ));
            }

            Ok(String::from_utf8_lossy(&execution.stdout).into_owned())
        })();

        let _ = std::fs::remove_file(&source_path);
        let _ = std::fs::remove_file(&output_path);

        let stdout = result.unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(stdout, "9.5\n-7.5\ntrue\n");
    }

    #[test]
    fn native_backend_executes_explicit_numeric_conversions() {
        use crate::compiler::Compiler;

        let id = super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stem = format!("byngo-numeric-conversion-{}-{}", std::process::id(), id);
        let source_path = std::env::temp_dir().join(format!("{stem}.s"));
        let output_path = std::env::temp_dir().join(&stem);

        let source = r#"
program NumericConversions

function main() {
    let a = to_float(42)
    let b = to_integer(3.9)
    let c = to_integer(-3.9)
    let d = to_integer(-9223372036854775808.0)

    println(a)
    println(b)
    println(c)
    println(d)
}
"#;

        let result = (|| -> Result<String, String> {
            std::fs::write(&source_path, source)
                .map_err(|error| format!("Could not write test source: {error}"))?;

            let module = Compiler::new()
                .compile_to_sir(source_path.to_str().unwrap())
                .map_err(|error| format!("Source compilation failed: {error:?}"))?;

            NativeBackend::build(&module, &output_path)?;

            let execution = Command::new(&output_path)
                .output()
                .map_err(|error| format!("Could not run native executable: {error}"))?;

            if !execution.status.success() {
                return Err(format!(
                    "Native executable failed:\n{}",
                    String::from_utf8_lossy(&execution.stderr)
                ));
            }

            Ok(String::from_utf8_lossy(&execution.stdout).into_owned())
        })();

        let _ = std::fs::remove_file(&source_path);
        let _ = std::fs::remove_file(&output_path);

        let stdout = result.unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(stdout, "42\n3\n-3\n-9223372036854775808\n");
    }

    #[test]
    fn native_integer_to_float_uses_ieee754_rounding() {
        let execution = run_native_instructions(
            "native_integer_to_float_ieee754_rounding",
            vec![
                Instruction::LoadConst {
                    destination: "integer_input".into(),
                    value: Value::Integer(i64::MAX),
                },
                Instruction::ConvertToFloat {
                    destination: "converted".into(),
                    operand: "integer_input".into(),
                },
                Instruction::LoadConst {
                    destination: "expected".into(),
                    value: Value::Float(9_223_372_036_854_775_808.0),
                },
                Instruction::Equal {
                    destination: "matches".into(),
                    left: "converted".into(),
                    right: "expected".into(),
                },
                Instruction::Call {
                    destination: None,
                    callee: "println".into(),
                    arguments: vec!["matches".into()],
                },
            ],
        );

        assert!(
            execution.status.success(),
            "Native executable failed: {}",
            String::from_utf8_lossy(&execution.stderr)
        );

        assert_eq!(String::from_utf8_lossy(&execution.stdout), "true\n");
    }

    #[test]
    fn native_backend_rejects_float_to_integer_upper_boundary() {
        use crate::compiler::Compiler;

        let id = super::NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stem = format!("byngo-numeric-range-{}-{}", std::process::id(), id);
        let source_path = std::env::temp_dir().join(format!("{stem}.s"));
        let output_path = std::env::temp_dir().join(&stem);

        let source = r#"
program NumericRangeError

function main() {
    let value = to_integer(9223372036854775808.0)
    println(value)
}
"#;

        let result = (|| -> Result<String, String> {
            std::fs::write(&source_path, source)
                .map_err(|error| format!("Could not write test source: {error}"))?;

            let module = Compiler::new()
                .compile_to_sir(source_path.to_str().unwrap())
                .map_err(|error| format!("Source compilation failed: {error:?}"))?;

            NativeBackend::build(&module, &output_path)?;

            let execution = Command::new(&output_path)
                .output()
                .map_err(|error| format!("Could not run native executable: {error}"))?;

            if execution.status.success() {
                return Err("Expected out-of-range conversion to fail".into());
            }

            Ok(String::from_utf8_lossy(&execution.stderr).into_owned())
        })();

        let _ = std::fs::remove_file(&source_path);
        let _ = std::fs::remove_file(&output_path);

        let stderr = result.unwrap_or_else(|error| panic!("{error}"));
        assert!(
            stderr.contains("outside the i64 range"),
            "Unexpected runtime error: {stderr}"
        );
    }
}
