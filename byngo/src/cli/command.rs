#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Build,
    Run,
    Check,
    Inspect,
}
