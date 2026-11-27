//! Memory optimization pass (store-to-load forwarding, dead-store elimination,
//! and private stack slot elimination) driven by `core/defs/passes/memopt.cdsl`,
//! `analysis::memory`, and cached `analysis::value_info`.

use crate::analysis::{memory, value_info};
use crate::passes::common::{UseSite, apply_edits, erase_operations, rule_error};
use crate::{Context, OpId, Pass, PassError, RegionId, ValueId};

#[allow(dead_code)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/memopt.rs"));
}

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

    fn run(&mut self, op: OpId, context: &Context) -> Result<(), PassError> {}
}
