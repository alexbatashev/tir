//! Dead code elimination pass driven by `core/defs/passes/dce.cdsl` and cached
//! `analysis::value_info` facts.

use crate::analysis::value_info;
use crate::passes::common::{erase_operations, rule_error};
use crate::{Context, OpId, Pass, PassError};

#[allow(dead_code)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/dce.rs"));
}

#[derive(Clone, Default)]
pub struct DeadCodeEliminationPass;

impl DeadCodeEliminationPass {
    pub fn new() -> Self {
        Self
    }
}

crate::register_pass!(DeadCodeEliminationPass, "dce");

impl Pass for DeadCodeEliminationPass {
    fn name(&self) -> &'static str {
        "dce"
    }

    fn run(&mut self, op: OpId, context: &Context) -> Result<(), PassError> {}
}
