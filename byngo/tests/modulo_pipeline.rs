use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST: AtomicU64 = AtomicU64::new(0);

#[test]
fn modulo_works_through_interpreter_and_native_pipeline() {
    let id = NEXT_TEST.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("byngo-modulo-pipeline-{}-{id}", std::process::id());

    let temp = std::env::temp_dir();
    let source_path = temp.join(format!("{prefix}.s"));
    let executable_path = temp.join(&prefix);

    let source = r#"
program ModuloPipeline

function main() {
    println(20 % 6)
    println(20 % 6 * 2)
    println(-10 % 3)
    println(7.5 % 2.0)
}
"#;

    let result = (|| -> Result<(), String> {
        std::fs::write(&source_path, source)
            .map_err(|error| format!("Could not write source: {error}"))?;

        let cli = env!("CARGO_BIN_EXE_byngo");

        let interpreted = Command::new(cli)
            .arg("run")
            .arg(&source_path)
            .output()
            .map_err(|error| format!("Could not run interpreter: {error}"))?;

        if !interpreted.status.success() {
            return Err(format!(
                "Interpreter failed:\n{}",
                String::from_utf8_lossy(&interpreted.stderr)
            ));
        }

        let build = Command::new(cli)
            .arg("build")
            .arg(&source_path)
            .arg("-o")
            .arg(&executable_path)
            .output()
            .map_err(|error| format!("Could not build native executable: {error}"))?;

        if !build.status.success() {
            return Err(format!(
                "Native compilation failed:\n{}",
                String::from_utf8_lossy(&build.stderr)
            ));
        }

        let native = Command::new(&executable_path)
            .output()
            .map_err(|error| format!("Could not run native executable: {error}"))?;

        if !native.status.success() {
            return Err(format!(
                "Native executable failed:\n{}",
                String::from_utf8_lossy(&native.stderr)
            ));
        }

        let expected = "2\n4\n-1\n1.5\n";
        let interpreter_output = String::from_utf8_lossy(&interpreted.stdout);
        let native_output = String::from_utf8_lossy(&native.stdout);

        if interpreter_output != expected {
            return Err(format!(
                "Interpreter output mismatch:\nexpected: {expected:?}\nactual:   {interpreter_output:?}"
            ));
        }

        if native_output != expected {
            return Err(format!(
                "Native output mismatch:\nexpected: {expected:?}\nactual:   {native_output:?}"
            ));
        }

        if interpreter_output != native_output {
            return Err(format!(
                "Interpreter/native output mismatch:\n{interpreter_output:?}\n{native_output:?}"
            ));
        }

        // Verify semantic analysis rejects mixed numeric types.
        let invalid_source = temp.join(format!("{prefix}-invalid.s"));
        let invalid_program = r#"
program InvalidModulo

function main() {
    let result = 5 % 2.0
}
"#;

        std::fs::write(&invalid_source, invalid_program)
            .map_err(|error| format!("Could not write invalid source: {error}"))?;

        let invalid = Command::new(cli)
            .arg("run")
            .arg(&invalid_source)
            .output()
            .map_err(|error| format!("Could not test invalid operands: {error}"))?;

        let _ = std::fs::remove_file(&invalid_source);

        if invalid.status.success() {
            return Err("Mixed Integer/Float modulo unexpectedly compiled".into());
        }

        Ok(())
    })();

    let _ = std::fs::remove_file(&source_path);
    let _ = std::fs::remove_file(&executable_path);

    result.unwrap_or_else(|error| panic!("{error}"));
}
