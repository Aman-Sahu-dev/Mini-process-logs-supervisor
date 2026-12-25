use anyhow::Result;
use nix::unistd::fork;
pub struct ProcessRunner;

impl ProcessRunner {
    pub fn new() -> Self {
        Self
    }
    pub fn run() -> Result<Logs> {}
}
