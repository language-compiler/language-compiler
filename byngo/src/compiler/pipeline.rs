use crate::compiler::context::CompilerContext;
use crate::compiler::stage::CompilerStage;
use crate::core::result::CompilerResult;

pub struct CompilerPipeline {
    stages: Vec<Box<dyn CompilerStage>>,
}

impl CompilerPipeline {
    pub fn new() -> Self {
        Self { stages: Vec::new() }
    }

    pub fn add_stage<T>(&mut self, stage: T)
    where
        T: CompilerStage + 'static,
    {
        self.stages.push(Box::new(stage));
    }

    pub fn run(&mut self, context: &mut CompilerContext) -> CompilerResult<()> {
        for stage in &mut self.stages {
            println!("==> {}", stage.name());
            stage.run(context)?;
        }

        Ok(())
    }
}
