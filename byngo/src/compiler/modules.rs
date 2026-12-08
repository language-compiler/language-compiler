use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::ast::{Block, Expression, Function, Program, Statement};
use crate::core::error::CompilerError;
use crate::core::result::CompilerResult;
use crate::lexer::lexer::Lexer;
use crate::parser::Parser;
use crate::source::SourceReader;

struct ModuleUnit {
    name: String,
    imports: Vec<String>,
    functions: Vec<Function>,
}

#[derive(Default)]
struct LoadState {
    completed: HashSet<PathBuf>,
    active: Vec<(PathBuf, String)>,
    module_paths: HashMap<String, PathBuf>,
    path_modules: HashMap<PathBuf, String>,
    modules: Vec<ModuleUnit>,
}

fn parse_source(path: &Path) -> CompilerResult<crate::ast::ParsedSource> {
    let display_path = path.to_string_lossy();
    let source = SourceReader::read(display_path.as_ref())?;
    let normalized = crate::normalizer::Normalizer::normalize(&source)?;
    let mut lexer = Lexer::new(&normalized);
    let tokens = lexer.tokenize()?;
    let mut parser = Parser::new(tokens);
    parser.parse()
}

pub fn load_program(path: &str) -> CompilerResult<Program> {
    let root_path = std::fs::canonicalize(path).map_err(|error| {
        CompilerError::io(format!("Cannot resolve root source '{}': {}", path, error))
    })?;

    let root = parse_source(&root_path)?;

    if root.module_name.is_some() {
        return Err(CompilerError::parser(
            "The root source file must declare a program, not a module",
        ));
    }

    let mut state = LoadState::default();
    let root_directory = root_path.parent().unwrap_or_else(|| Path::new("."));

    let mut root_imports = HashSet::new();

    for import in &root.imports {
        if root_imports.insert(import.clone()) {
            load_module(import, root_directory, &mut state)?;
        }
    }

    let qualified_functions: HashSet<String> = state
        .modules
        .iter()
        .flat_map(|module| {
            module
                .functions
                .iter()
                .map(move |function| format!("{}.{}", module.name, function.name))
        })
        .collect();
    let root_function_names: HashSet<String> = root
        .program
        .functions
        .iter()
        .map(|function| function.name.clone())
        .collect();

    let mut combined_functions = root.program.functions.clone();

    for module in &mut state.modules {
        let local_functions: HashSet<String> = module
            .functions
            .iter()
            .map(|function| function.name.clone())
            .collect();

        let mut allowed_modules: HashSet<String> = module.imports.iter().cloned().collect();
        allowed_modules.insert(module.name.clone());

        for function in &mut module.functions {
            rewrite_local_calls(
                &mut function.body,
                &module.name,
                &local_functions,
                &function.parameters,
            );

            validate_block_calls(
                &function.body,
                &allowed_modules,
                &qualified_functions,
                &root_function_names,
            )?;

            function.name = format!("{}.{}", module.name, function.name);
            combined_functions.push(function.clone());
        }
    }

    let root_allowed: HashSet<String> = root.imports.iter().cloned().collect();

    let no_forbidden_unqualified_functions = HashSet::new();
    for function in &root.program.functions {
        validate_block_calls(
            &function.body,
            &root_allowed,
            &qualified_functions,
            &no_forbidden_unqualified_functions,
        )?;
    }

    Ok(Program {
        name: root.program.name,
        functions: combined_functions,
    })
}

fn load_module(
    requested_name: &str,
    importer_directory: &Path,
    state: &mut LoadState,
) -> CompilerResult<()> {
    let relative_name = format!("{}.s", requested_name.replace('.', "/"));
    let requested_path = importer_directory.join(relative_name);

    let canonical_path = std::fs::canonicalize(&requested_path).map_err(|error| {
        CompilerError::io(format!(
            "Cannot find imported module '{}' at '{}': {}",
            requested_name,
            requested_path.display(),
            error
        ))
    })?;

    if let Some(position) = state
        .active
        .iter()
        .position(|(active_path, _)| active_path == &canonical_path)
    {
        let mut chain: Vec<String> = state.active[position..]
            .iter()
            .map(|(_, name)| name.clone())
            .collect();
        chain.push(requested_name.to_string());

        return Err(CompilerError::semantic(format!(
            "Circular module dependency: {}",
            chain.join(" -> ")
        )));
    }

    if let Some(existing_path) = state.module_paths.get(requested_name) {
        if existing_path != &canonical_path {
            return Err(CompilerError::semantic(format!(
                "Duplicate module identity '{}': it resolves to more than one source file",
                requested_name
            )));
        }
    }

    if state.completed.contains(&canonical_path) {
        let actual_name = state.path_modules.get(&canonical_path);

        if actual_name.map(String::as_str) != Some(requested_name) {
            return Err(CompilerError::semantic(format!(
                "Module identity mismatch: import '{}' refers to a file declaring '{}'",
                requested_name,
                actual_name.map(String::as_str).unwrap_or("<unknown>")
            )));
        }

        return Ok(());
    }

    let parsed = parse_source(&canonical_path)?;

    let declared_name = parsed.module_name.as_deref().ok_or_else(|| {
        CompilerError::parser(format!(
            "Imported source '{}' must declare a module",
            canonical_path.display()
        ))
    })?;

    if declared_name != requested_name {
        return Err(CompilerError::semantic(format!(
            "Module identity mismatch: imported '{}' but '{}' declares module '{}'",
            requested_name,
            canonical_path.display(),
            declared_name
        )));
    }

    state
        .module_paths
        .insert(requested_name.to_string(), canonical_path.clone());
    state
        .path_modules
        .insert(canonical_path.clone(), requested_name.to_string());

    state
        .active
        .push((canonical_path.clone(), requested_name.to_string()));

    let directory = canonical_path.parent().unwrap_or_else(|| Path::new("."));
    let mut seen_imports = HashSet::new();

    for import in &parsed.imports {
        if seen_imports.insert(import.clone()) {
            load_module(import, directory, state)?;
        }
    }

    state.active.pop();
    state.completed.insert(canonical_path);

    state.modules.push(ModuleUnit {
        name: requested_name.to_string(),
        imports: parsed.imports,
        functions: parsed.program.functions,
    });

    Ok(())
}

fn rewrite_local_calls(
    block: &mut Block,
    module_name: &str,
    local_functions: &HashSet<String>,
    parameters: &[String],
) {
    let mut shadowed_names: HashSet<String> = parameters.iter().cloned().collect();
    rewrite_block_local_calls(block, module_name, local_functions, &mut shadowed_names);
}

fn rewrite_block_local_calls(
    block: &mut Block,
    module_name: &str,
    local_functions: &HashSet<String>,
    shadowed_names: &mut HashSet<String>,
) {
    for statement in &mut block.statements {
        match statement {
            Statement::Let { name, value } => {
                // The semantic analyzer defines a let binding before analyzing its initializer.
                shadowed_names.insert(name.clone());
                rewrite_expression(value, module_name, local_functions, shadowed_names);
            }
            Statement::Assign { value, .. }
            | Statement::Return(value)
            | Statement::Expression(value) => {
                rewrite_expression(value, module_name, local_functions, shadowed_names);
            }
            Statement::If {
                condition,
                then_block,
                else_block,
            } => {
                rewrite_expression(condition, module_name, local_functions, shadowed_names);
                let mut then_shadowed = shadowed_names.clone();
                rewrite_block_local_calls(
                    then_block,
                    module_name,
                    local_functions,
                    &mut then_shadowed,
                );
                if let Some(block) = else_block {
                    let mut else_shadowed = shadowed_names.clone();
                    rewrite_block_local_calls(
                        block,
                        module_name,
                        local_functions,
                        &mut else_shadowed,
                    );
                }
            }
            Statement::While { condition, body } => {
                rewrite_expression(condition, module_name, local_functions, shadowed_names);
                let mut body_shadowed = shadowed_names.clone();
                rewrite_block_local_calls(body, module_name, local_functions, &mut body_shadowed);
            }
            Statement::Loop { body } => {
                let mut body_shadowed = shadowed_names.clone();
                rewrite_block_local_calls(body, module_name, local_functions, &mut body_shadowed);
            }
            Statement::Break | Statement::Continue => {}
        }
    }
}

fn rewrite_expression(
    expression: &mut Expression,
    module_name: &str,
    local_functions: &HashSet<String>,
    shadowed_names: &HashSet<String>,
) {
    match expression {
        Expression::Binary { left, right, .. } => {
            rewrite_expression(left, module_name, local_functions, shadowed_names);
            rewrite_expression(right, module_name, local_functions, shadowed_names);
        }
        Expression::Unary { operand, .. } => {
            rewrite_expression(operand, module_name, local_functions, shadowed_names);
        }
        Expression::Call { callee, arguments } => {
            if let Expression::Identifier(name) = &mut **callee {
                if !name.contains('.')
                    && local_functions.contains(name)
                    && !shadowed_names.contains(name)
                {
                    *name = format!("{}.{}", module_name, name);
                }
            }

            for argument in arguments {
                rewrite_expression(argument, module_name, local_functions, shadowed_names);
            }
        }
        Expression::Literal(_) | Expression::Identifier(_) => {}
    }
}

fn validate_block_calls(
    block: &Block,
    allowed_modules: &HashSet<String>,
    qualified_functions: &HashSet<String>,
    forbidden_unqualified_functions: &HashSet<String>,
) -> CompilerResult<()> {
    for statement in &block.statements {
        match statement {
            Statement::Let { value, .. }
            | Statement::Assign { value, .. }
            | Statement::Return(value)
            | Statement::Expression(value) => {
                validate_expression_calls(
                    value,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
            }
            Statement::If {
                condition,
                then_block,
                else_block,
            } => {
                validate_expression_calls(
                    condition,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
                validate_block_calls(
                    then_block,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
                if let Some(block) = else_block {
                    validate_block_calls(
                        block,
                        allowed_modules,
                        qualified_functions,
                        forbidden_unqualified_functions,
                    )?;
                }
            }
            Statement::While { condition, body } => {
                validate_expression_calls(
                    condition,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
                validate_block_calls(
                    body,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
            }
            Statement::Loop { body } => {
                validate_block_calls(
                    body,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
            }
            Statement::Break | Statement::Continue => {}
        }
    }

    Ok(())
}

fn validate_expression_calls(
    expression: &Expression,
    allowed_modules: &HashSet<String>,
    qualified_functions: &HashSet<String>,
    forbidden_unqualified_functions: &HashSet<String>,
) -> CompilerResult<()> {
    match expression {
        Expression::Binary { left, right, .. } => {
            validate_expression_calls(
                left,
                allowed_modules,
                qualified_functions,
                forbidden_unqualified_functions,
            )?;
            validate_expression_calls(
                right,
                allowed_modules,
                qualified_functions,
                forbidden_unqualified_functions,
            )?;
        }
        Expression::Unary { operand, .. } => {
            validate_expression_calls(
                operand,
                allowed_modules,
                qualified_functions,
                forbidden_unqualified_functions,
            )?;
        }
        Expression::Call { callee, arguments } => {
            if let Expression::Identifier(name) = &**callee {
                if !name.contains('.') && forbidden_unqualified_functions.contains(name) {
                    return Err(CompilerError::semantic(format!(
                        "Root-program function '{}' is not accessible from an imported module when called without a module qualifier",
                        name
                    )));
                }

                if let Some((module_name, _)) = name.rsplit_once('.') {
                    if !allowed_modules.contains(module_name) {
                        return Err(CompilerError::semantic(format!(
                            "Module '{}' is not imported in this source unit",
                            module_name
                        )));
                    }

                    if !qualified_functions.contains(name) {
                        return Err(CompilerError::semantic(format!(
                            "Unknown qualified function '{}'",
                            name
                        )));
                    }
                }
            }

            for argument in arguments {
                validate_expression_calls(
                    argument,
                    allowed_modules,
                    qualified_functions,
                    forbidden_unqualified_functions,
                )?;
            }
        }
        Expression::Literal(_) | Expression::Identifier(_) => {}
    }

    Ok(())
}
