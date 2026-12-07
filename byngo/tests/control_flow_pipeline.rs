use byngo::backend::NativeBackend;
use byngo::compiler::Compiler;
use byngo::runtime::Interpreter;
use byngo::sir::SirVerifier;
use std::fs;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST_ID: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(std::path::PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let id = NEXT_TEST_ID.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("byngo-control-flow-{}-{}", std::process::id(), id));

        fs::create_dir_all(&path).expect("create test directory");
        Self(path)
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn compile_source(source: &str, directory: &TestDirectory) -> byngo::sir::Module {
    let source_path = directory.path().join("test.s");
    fs::write(&source_path, source).expect("write test source");

    let path = source_path.to_str().expect("UTF-8 test path");
    Compiler::new()
        .compile_to_sir(path)
        .unwrap_or_else(|error| panic!("source compilation failed: {error}"))
}

fn assert_pipeline_output(source: &str, expected: &str) {
    let directory = TestDirectory::new();
    let module = compile_source(source, &directory);

    SirVerifier::verify_module(&module).expect("builder-generated SIR should pass verification");

    let mut interpreter = Interpreter::capturing();
    interpreter
        .run_module(&module)
        .expect("interpreter execution should succeed");

    let interpreter_output = interpreter.take_output();
    assert_eq!(interpreter_output, expected, "interpreter output");

    let executable = directory.path().join("native-test");
    NativeBackend::build(&module, &executable).expect("native compilation should succeed");

    let execution = Command::new(&executable)
        .output()
        .expect("native executable should run");

    assert!(
        execution.status.success(),
        "native execution failed: {}",
        String::from_utf8_lossy(&execution.stderr)
    );

    let native_output = String::from_utf8(execution.stdout).expect("native output should be UTF-8");

    assert_eq!(native_output, expected, "native output");
    assert_eq!(interpreter_output, native_output);
}

#[test]
fn control_flow_pipeline_matches_interpreter_and_native() {
    let cases = [
        (
            "if_else",
            r#"
program IfElse
function main() {
    let x = 10
    if x > 5 {
        print("greater")
    } else {
        print("smaller")
    }
}
"#,
            "greater\n",
        ),
        (
            "if_without_else",
            r#"
program IfWithoutElse
function main() {
    let x = 3
    if x == 3 {
        print("matched")
    }
    print("finished")
}
"#,
            "matched\nfinished\n",
        ),
        (
            "nested_if",
            r#"
program NestedIf
function main() {
    let x = 8
    if x > 5 {
        if x < 10 {
            print("inside")
        } else {
            print("upper")
        }
    } else {
        print("lower")
    }
}
"#,
            "inside\n",
        ),
        (
            "while",
            r#"
program WhileTest
function main() {
    let x = 0
    while x < 3 {
        print(x)
        x = x + 1
    }
}
"#,
            "0\n1\n2\n",
        ),
        (
            "break",
            r#"
program BreakTest
function main() {
    let x = 0
    loop {
        print(x)
        x = x + 1
        if x == 3 {
            break
        }
    }
}
"#,
            "0\n1\n2\n",
        ),
        (
            "continue",
            r#"
program ContinueTest
function main() {
    let x = 0
    loop {
        x = x + 1
        if x == 2 {
            continue
        }
        print(x)
        if x == 4 {
            break
        }
    }
}
"#,
            "1\n3\n4\n",
        ),
        (
            "while_continue",
            r#"
program WhileContinue
function main() {
    let sum = 0
    let i = 0
    while i < 10 {
        i = i + 1
        if i == 5 {
            continue
        }
        sum = sum + i
    }
    print(sum)
}
"#,
            "50\n",
        ),
        (
            "nested_loops",
            r#"
program NestedLoops
function main() {
    let outer = 0
    loop {
        outer = outer + 1
        let inner = 0
        loop {
            inner = inner + 1
            if inner == 2 {
                break
            }
            print(inner)
        }
        if outer == 2 {
            break
        }
        print(outer)
    }
}
"#,
            "1\n1\n1\n",
        ),
        (
            "return_branch",
            r#"
program ReturnBranch
function main() {
    let x = 5
    if x > 3 {
        print("returning")
        return 0
    } else {
        print("other")
    }
    print("after")
}
"#,
            "returning\n",
        ),
        (
            "return_nested",
            r#"
program ReturnNested
function main() {
    let x = 8
    if x > 5 {
        if x < 10 {
            print("nested return")
            return 0
        }
        print("inner finished")
    } else {
        print("outer else")
    }
    print("after")
}
"#,
            "nested return\n",
        ),
        (
            "both_branches_return",
            r#"
program BothReturn
function main() {
    let x = 5
    if x > 3 {
        print("then")
        return 0
    } else {
        print("else")
        return 0
    }
}
"#,
            "then\n",
        ),
        (
            "conditional_break",
            r#"
program ConditionalBreak
function main() {
    let x = 0
    loop {
        x = x + 1
        if x == 3 {
            if x > 2 {
                break
            }
        }
        print(x)
    }
    print("loop finished")
}
"#,
            "1\n2\nloop finished\n",
        ),
        (
            "conditional_continue",
            r#"
program ConditionalContinue
function main() {
    let x = 0
    while x < 5 {
        x = x + 1
        if x == 2 {
            if x > 1 {
                continue
            }
        }
        print(x)
    }
    print("loop finished")
}
"#,
            "1\n3\n4\n5\nloop finished\n",
        ),
    ];

    for (name, source, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            assert_pipeline_output(source, expected);
        });

        if let Err(payload) = result {
            eprintln!("Control-flow case failed: {name}");
            std::panic::resume_unwind(payload);
        }
    }
}

#[test]
fn break_outside_loop_is_rejected() {
    let directory = TestDirectory::new();
    let source = r#"
program InvalidBreak
function main() {
    break
}
"#;

    let source_path = directory.path().join("invalid-break.s");
    fs::write(&source_path, source).expect("write source");

    let result = Compiler::new().compile_to_sir(source_path.to_str().expect("UTF-8 test path"));

    assert!(result.is_err(), "break outside a loop must be rejected");
    assert!(
        result.unwrap_err().to_string().contains("break"),
        "error should identify break"
    );
}

#[test]
fn continue_outside_loop_is_rejected() {
    let directory = TestDirectory::new();
    let source = r#"
program InvalidContinue
function main() {
    continue
}
"#;

    let source_path = directory.path().join("invalid-continue.s");
    fs::write(&source_path, source).expect("write source");

    let result = Compiler::new().compile_to_sir(source_path.to_str().expect("UTF-8 test path"));

    assert!(result.is_err(), "continue outside a loop must be rejected");
    assert!(
        result.unwrap_err().to_string().contains("continue"),
        "error should identify continue"
    );
}
