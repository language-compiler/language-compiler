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
