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
}
