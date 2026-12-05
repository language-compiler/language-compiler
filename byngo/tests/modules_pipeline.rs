use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEST: AtomicU64 = AtomicU64::new(0);

fn temporary_directory(label: &str) -> std::path::PathBuf {
    let id = NEXT_TEST.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("byngo-modules-{label}-{}-{id}", std::process::id()));

    std::fs::create_dir_all(&path).expect("should create temporary directory");
    path
}

#[test]
fn nested_modules_work_in_interpreter_and_native_pipeline() {
    let directory = temporary_directory("nested");
    let geometry = directory.join("geometry");

    std::fs::create_dir_all(&geometry).expect("should create geometry directory");

    std::fs::write(
        directory.join("main.s"),
        r#"
program ModuleIntegration

import geometry.vector
import geometry.vector

function main() {
    println(geometry.vector.twice(5))
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        geometry.join("vector.s"),
        r#"
module geometry.vector

import math

function twice(value) {
    return math.add(value, value)
}
"#,
    )
    .expect("should write vector module");

    std::fs::write(
        geometry.join("math.s"),
        r#"
module math

function add(left, right) {
    return left + right
}
"#,
    )
    .expect("should write math module");

    let cli = env!("CARGO_BIN_EXE_byngo");
    let source = directory.join("main.s");
    let executable = directory.join("module-program");

    let interpreted = Command::new(cli)
        .arg("run")
        .arg(&source)
        .output()
        .expect("should run interpreter");

    assert!(
        interpreted.status.success(),
        "Interpreter failed:\n{}",
        String::from_utf8_lossy(&interpreted.stderr)
    );

    assert_eq!(String::from_utf8_lossy(&interpreted.stdout), "10\n");

    let build = Command::new(cli)
        .arg("build")
        .arg(&source)
        .arg("-o")
        .arg(&executable)
        .output()
        .expect("should run native compiler");

    assert!(
        build.status.success(),
        "Native compilation failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let native = Command::new(&executable)
        .output()
        .expect("should run native executable");

    assert!(
        native.status.success(),
        "Native execution failed:\n{}",
        String::from_utf8_lossy(&native.stderr)
    );

    assert_eq!(String::from_utf8_lossy(&native.stdout), "10\n");

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn circular_module_dependencies_are_rejected() {
    let directory = temporary_directory("cycle");

    std::fs::write(
        directory.join("main.s"),
        "program CycleTest\nimport alpha\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("alpha.s"),
        "module alpha\nimport beta\nfunction first() {}\n",
    )
    .expect("should write alpha module");

    std::fs::write(
        directory.join("beta.s"),
        "module beta\nimport alpha\nfunction second() {}\n",
    )
    .expect("should write beta module");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("check")
        .arg(directory.join("main.s"))
        .output()
        .expect("should run compiler");

    assert!(
        !result.status.success(),
        "Circular dependency should have been rejected"
    );

    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    assert!(
        diagnostic.contains("Circular module dependency"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn imported_module_identity_must_match_requested_name() {
    let directory = temporary_directory("identity");

    std::fs::write(
        directory.join("main.s"),
        "program IdentityTest\nimport math\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        "module arithmetic\nfunction add(a, b) { return a + b }\n",
    )
    .expect("should write module source");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("check")
        .arg(directory.join("main.s"))
        .output()
        .expect("should run compiler");

    assert!(
        !result.status.success(),
        "Mismatched module identity should have been rejected"
    );

    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    assert!(
        diagnostic.contains("Module identity mismatch"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}
