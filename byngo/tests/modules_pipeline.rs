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
// Additional module-loader edge-case coverage.

fn module_check_result(source: &std::path::Path) -> (bool, String) {
    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("check")
        .arg(source)
        .output()
        .expect("should run compiler");

    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    (result.status.success(), diagnostic)
}

#[test]
fn missing_imported_module_is_rejected() {
    let directory = temporary_directory("missing");

    std::fs::write(
        directory.join("main.s"),
        "program MissingTest\nimport absent\nfunction main() {}\n",
    )
    .expect("should write root source");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(!success, "Missing module should have been rejected");
    assert!(
        diagnostic.contains("Cannot find imported module"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn imported_functions_must_be_called_with_qualified_names() {
    let directory = temporary_directory("unqualified");

    std::fs::write(
        directory.join("main.s"),
        r#"
program UnqualifiedImportTest
import math

function main() {
    println(add(1, 2))
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        "module math\nfunction add(a, b) { return a + b }\n",
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "Unqualified imported function call should have been rejected"
    );
    assert!(
        diagnostic.contains("add"),
        "Expected diagnostic to identify the unresolved function:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn transitive_imports_are_not_visible_without_direct_import() {
    let directory = temporary_directory("transitive");

    std::fs::write(
        directory.join("main.s"),
        r#"
program TransitiveImportTest
import alpha

function main() {
    println(beta.value())
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("alpha.s"),
        "module alpha\nimport beta\nfunction first() { return beta.value() }\n",
    )
    .expect("should write alpha module");

    std::fs::write(
        directory.join("beta.s"),
        "module beta\nfunction value() { return 42 }\n",
    )
    .expect("should write beta module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "A transitive dependency should not be directly visible"
    );
    assert!(
        diagnostic.contains("not imported in this source unit"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn unknown_function_in_imported_module_is_rejected() {
    let directory = temporary_directory("unknown-function");

    std::fs::write(
        directory.join("main.s"),
        r#"
program UnknownFunctionTest
import math

function main() {
    println(math.missing())
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        "module math\nfunction add(a, b) { return a + b }\n",
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(!success, "Unknown qualified function should be rejected");
    assert!(
        diagnostic.contains("Unknown qualified function 'math.missing'"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn imports_after_declarations_are_rejected() {
    let directory = temporary_directory("late-import");

    std::fs::write(
        directory.join("main.s"),
        r#"
program LateImportTest

function main() {}

import math
"#,
    )
    .expect("should write root source");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(!success, "Late import should have been rejected");
    assert!(
        diagnostic
            .contains("Imports must appear immediately after the program or module declaration"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn duplicate_module_identity_from_different_files_is_rejected() {
    let directory = temporary_directory("duplicate-identity");
    let alpha = directory.join("alpha");
    let beta = directory.join("beta");

    std::fs::create_dir_all(&alpha).expect("should create alpha directory");
    std::fs::create_dir_all(&beta).expect("should create beta directory");

    std::fs::write(
        directory.join("main.s"),
        "program DuplicateIdentityTest\nimport alpha.core\nimport beta.core\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        alpha.join("core.s"),
        "module alpha.core\nimport math\nfunction first() { return math.value() }\n",
    )
    .expect("should write alpha core module");

    std::fs::write(
        alpha.join("math.s"),
        "module math\nfunction value() { return 1 }\n",
    )
    .expect("should write alpha math module");

    std::fs::write(
        beta.join("core.s"),
        "module beta.core\nimport math\nfunction second() { return math.value() }\n",
    )
    .expect("should write beta core module");

    std::fs::write(
        beta.join("math.s"),
        "module math\nfunction value() { return 2 }\n",
    )
    .expect("should write beta math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "Two different files declaring the same module identity should be rejected"
    );
    assert!(
        diagnostic.contains("Duplicate module identity 'math'"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn recursive_functions_inside_modules_work() {
    let directory = temporary_directory("module-recursion");

    std::fs::write(
        directory.join("main.s"),
        r#"
program ModuleRecursionTest
import math

function main() {
    println(math.countdown(5))
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        r#"
module math

function countdown(n) {
    if (n == 0) {
        return 0
    }
    return countdown(n - 1)
}
"#,
    )
    .expect("should write math module");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("run")
        .arg(directory.join("main.s"))
        .output()
        .expect("should run interpreter");

    assert!(
        result.status.success(),
        "Module recursion failed:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );

    assert_eq!(String::from_utf8_lossy(&result.stdout), "0\n");

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn multiple_modules_can_share_one_dependency() {
    let directory = temporary_directory("shared-dependency");

    std::fs::write(
        directory.join("main.s"),
        r#"
program SharedDependencyTest
import alpha
import beta

function main() {
    println(alpha.first() + beta.second())
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("alpha.s"),
        r#"
module alpha
import shared

function first() {
    return shared.value()
}
"#,
    )
    .expect("should write alpha module");

    std::fs::write(
        directory.join("beta.s"),
        r#"
module beta
import shared

function second() {
    return shared.value()
}
"#,
    )
    .expect("should write beta module");

    std::fs::write(
        directory.join("shared.s"),
        "module shared\nfunction value() { return 21 }\n",
    )
    .expect("should write shared module");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("run")
        .arg(directory.join("main.s"))
        .output()
        .expect("should run interpreter");

    assert!(
        result.status.success(),
        "Shared dependency failed:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );

    assert_eq!(String::from_utf8_lossy(&result.stdout), "42\n");

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn cross_module_function_argument_count_is_validated() {
    let directory = temporary_directory("module-arity");

    std::fs::write(
        directory.join("main.s"),
        r#"
program ModuleArityTest
import math

function main() {
    println(math.add(1))
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        "module math\nfunction add(left, right) { return left + right }\n",
    )
    .expect("should write math module");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("check")
        .arg(directory.join("main.s"))
        .output()
        .expect("should run compiler");

    let diagnostic = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );

    assert!(
        !result.status.success(),
        "Incorrect cross-module argument count should be rejected"
    );

    assert!(
        diagnostic.contains("argument") && diagnostic.contains("2"),
        "Expected an argument-count diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn normalization_runs_for_root_and_imported_modules() {
    let directory = temporary_directory("normalization");
    let source = directory.join("main.s");
    let module = directory.join("math.s");
    let executable = directory.join("normalized-program");

    std::fs::write(
        &source,
        r#"
program NormalizerIntegration
import math

function main() {
    let user = 0
    user becomes 7
    set user to 9

    if (user equals 9) {
        println(math.equals(user))
    }

    if (user greater than 8) {
        println("normalized")
    }
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        &module,
        r#"
module math

function equals(value) {
    return value
}

function positive(value) {
    if (value is greater than 0) {
        return value
    }
    return 0
}
"#,
    )
    .expect("should write imported module");

    let cli = env!("CARGO_BIN_EXE_byngo");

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

    assert_eq!(
        String::from_utf8_lossy(&interpreted.stdout),
        "9\nnormalized\n"
    );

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

    assert_eq!(String::from_utf8_lossy(&native.stdout), "9\nnormalized\n");

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn duplicate_function_name_inside_module_is_rejected() {
    let directory = temporary_directory("duplicate-module-function");

    std::fs::write(
        directory.join("main.s"),
        "program DuplicateModuleFunctionTest\nimport math\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        r#"
module math

function add(left, right) {
    return left + right
}

function add(first, second) {
    return first + second
}
"#,
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "Duplicate qualified function declarations should be rejected"
    );
    assert!(
        !diagnostic.is_empty(),
        "Expected a diagnostic for the duplicate module function"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn different_modules_can_define_functions_with_the_same_local_name() {
    let directory = temporary_directory("same-local-function-name");

    let source = directory.join("main.s");

    std::fs::write(
        &source,
        r#"
program SameLocalFunctionNameTest
import alpha
import beta

function main() {
    println(alpha.value() + beta.value())
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("alpha.s"),
        "module alpha\nfunction value() { return 20 }\n",
    )
    .expect("should write alpha module");

    std::fs::write(
        directory.join("beta.s"),
        "module beta\nfunction value() { return 22 }\n",
    )
    .expect("should write beta module");

    let result = Command::new(env!("CARGO_BIN_EXE_byngo"))
        .arg("run")
        .arg(&source)
        .output()
        .expect("should run interpreter");

    assert!(
        result.status.success(),
        "Same local function names in separate modules should be allowed:\n{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&result.stdout), "42\n");

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn module_cannot_access_root_program_functions_unqualified() {
    let directory = temporary_directory("root-function-visibility");

    std::fs::write(
        directory.join("main.s"),
        r#"
program RootFunctionVisibilityTest
import math

function secret() {
    return 42
}

function main() {
    println(math.value())
}
"#,
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        r#"
module math

function value() {
    return secret()
}
"#,
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "An imported module must not access root-program functions by unqualified name"
    );
    assert!(
        diagnostic.contains("Root-program function 'secret' is not accessible"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn module_local_function_call_respects_parameter_shadowing() {
    let directory = temporary_directory("parameter-shadowing");

    std::fs::write(
        directory.join("main.s"),
        "program ParameterShadowingTest\nimport math\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        r#"
module math

function helper() {
    return 42
}

function invoke(helper) {
    return helper()
}
"#,
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "A parameter must shadow a same-named module function"
    );
    assert!(
        diagnostic.contains("'helper' is not callable"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn module_local_function_call_respects_local_variable_shadowing() {
    let directory = temporary_directory("local-variable-shadowing");

    std::fs::write(
        directory.join("main.s"),
        "program LocalVariableShadowingTest\nimport math\nfunction main() {}\n",
    )
    .expect("should write root source");

    std::fs::write(
        directory.join("math.s"),
        r#"
module math

function helper() {
    return 42
}

function invoke() {
    let helper = 1
    return helper()
}
"#,
    )
    .expect("should write math module");

    let (success, diagnostic) = module_check_result(&directory.join("main.s"));

    assert!(
        !success,
        "A local variable must shadow a same-named module function"
    );
    assert!(
        diagnostic.contains("'helper' is not callable"),
        "Unexpected diagnostic:\n{diagnostic}"
    );

    let _ = std::fs::remove_dir_all(&directory);
}
