use byngo::backend::NativeBackend;
use byngo::compiler::Compiler;
use byngo::core::version::VERSION;
use byngo::sir::Printer;

use std::env;
use std::path::PathBuf;
use std::process;

fn usage() {
    println!("Byngo Compiler {}", VERSION);
    println!();
    println!("Usage:");
    println!("  byngo build <source.s> [-o <output>]");
    println!("  byngo run <source.s>");
    println!("  byngo check <source.s>");
    println!("  byngo inspect <source.s>");
    println!("  byngo <source.s>");
    println!();
    println!("Options:");
    println!("  -h, --help       Show this help");
    println!("  -V, --version    Show compiler version");
}

fn execute() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        usage();
        return Ok(());
    }

    if args[0] == "--version" || args[0] == "-V" {
        println!("Byngo {}", VERSION);
        return Ok(());
    }

    let compiler = Compiler::new();

    match args[0].as_str() {
        "build" => {
            if args.len() < 2 {
                return Err("Usage: byngo build <source.s> [-o <output>]".into());
            }

            let source = PathBuf::from(&args[1]);

            let mut output = source
                .file_stem()
                .map(PathBuf::from)
                .ok_or("Could not determine output filename")?;

            let mut index = 2;

            while index < args.len() {
                match args[index].as_str() {
                    "-o" | "--output" => {
                        index += 1;

                        if index >= args.len() {
                            return Err("Missing filename after -o".into());
                        }

                        output = PathBuf::from(&args[index]);
                    }

                    option => {
                        return Err(format!("Unknown build option: {}", option));
                    }
                }

                index += 1;
            }

            let source_path = source.to_str().ok_or("Invalid source filename")?;

            let sir = compiler
                .compile_to_sir(source_path)
                .map_err(|error| error.to_string())?;

            NativeBackend::build(&sir, &output)?;

            println!("Native executable created: {}", output.display());

            Ok(())
        }

        "run" => {
            if args.len() != 2 {
                return Err("Usage: byngo run <source.s>".into());
            }

            compiler
                .compile(&args[1])
                .map_err(|error| error.to_string())
        }

        "check" => {
            if args.len() != 2 {
                return Err("Usage: byngo check <source.s>".into());
            }

            compiler
                .compile_to_sir(&args[1])
                .map_err(|error| error.to_string())?;

            println!("Check successful.");

            Ok(())
        }

        "inspect" => {
            if args.len() != 2 {
                return Err("Usage: byngo inspect <source.s>".into());
            }

            let sir = compiler
                .compile_to_sir(&args[1])
                .map_err(|error| error.to_string())?;

            Printer::print(&sir);

            Ok(())
        }

        _ => {
            if args.len() != 1 {
                return Err("Provide one source file for interpreter execution.".into());
            }

            compiler
                .compile(&args[0])
                .map_err(|error| error.to_string())
        }
    }
}

fn main() {
    if let Err(error) = execute() {
        eprintln!("Error: {}", error);
        process::exit(1);
    }
}
