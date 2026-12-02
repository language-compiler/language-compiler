use super::command::Command;
use super::options::CliOptions;

#[derive(Debug)]
pub struct CliRequest {
    pub command: Command,
    pub file: String,
    pub options: CliOptions,
}
