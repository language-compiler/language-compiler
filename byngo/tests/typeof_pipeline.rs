use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST: AtomicU64 = AtomicU64::new(0);

#[test]
fn typeof_works_through_interpreter_and_native_pipeline() {
    let id = NEXT_TEST.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("byngo-typeof-pipeline-{}-{id}", std::process::id());

    let temp = std::env::temp_dir();
    let source_path = temp.join(format!("{prefix}.s"));
    let executable_path = temp.join(&prefix);

    let source = r#"
program TypeOfIntegration

function no_result() {
    println("function executed")
}

function main() {
    println(typeof(42))
    println(typeof(3.14))
    println(typeof(true))
    println(typeof("Byngo"))
    println(typeof(no_result()))
}
"#;

    std::fs::write(&source_path, source)
        .expect("should write temporary Byngo source");

    let cli = env!("CARGO_BIN_EXE_byngo");

    // Interpreter execution
    let interpreted = Command::new(cli)
        .arg("run")
        .arg(&source_path)
        .output()
        .expect("should execute Byngo interpreter");

    assert!(
        interpreted.status.success(),
        "Interpreter failed:\n{}",
        String::from_utf8_lossy(&interpreted.stderr)
    );

    // Native compilation
    let build = Command::new(cli)
        .arg("build")
        .arg(&source_path)
        .arg("-o")
        .arg(&executable_path)
        .output()
        .expect("should execute Byngo native compiler");

    assert!(
        build.status.success(),
        "Native compilation failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );

    // Native execution
    let native = Command::new(&executable_path)
        .output()
        .expect("should execute compiled native program");

    assert!(
        native.status.success(),
        "Native executable failed:\n{}",
        String::from_utf8_lossy(&native.stderr)
    );

    let expected = concat!(
        "integer\n",
        "float\n",
        "boolean\n",
        "string\n",
        "function executed\n",
        "null\n"
    );

    let interpreter_output = String::from_utf8_lossy(&interpreted.stdout);
    let native_output = String::from_utf8_lossy(&native.stdout);

    assert_eq!(interpreter_output, expected, "Interpreter output mismatch");
    assert_eq!(native_output, expected, "Native output mismatch");
    assert_eq!(
        interpreter_output, native_output,
        "Interpreter and native outputs differ"
    );

    // Remove temporary test files.
    let _ = std::fs::remove_file(&source_path);
    let _ = std::fs::remove_file(&executable_path);
}
