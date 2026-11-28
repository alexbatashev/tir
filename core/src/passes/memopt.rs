use crate::{Context, OpId, Pass, PassError};

#[derive(Clone, Default)]
pub struct MemoryOptPass;

impl MemoryOptPass {
    pub fn new() -> Self {
        Self
    }
}

crate::register_pass!(MemoryOptPass, "memopt");

impl Pass for MemoryOptPass {
    fn name(&self) -> &'static str {
        "memopt"
    }

    fn run(&mut self, _op: OpId, _context: &Context) -> Result<(), PassError> {
        Err(PassError::InvalidRuleSet(
            stringify!(memopt is unavailable in the current IR).into(),
        ))
    }
}
