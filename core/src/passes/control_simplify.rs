//! Control-flow & structured control-flow simplification pass driven by
//! `core/defs/passes/control_simplify.cdsl` and cached `analysis::value_info`.

use crate::analysis::value_info;
use crate::passes::common::{UseSite, apply_edits, rule_error};
use crate::{Context, OpId, Pass, PassError, RegionId, ValueId};

#[allow(dead_code)]
mod generated {
    include!(concat!(env!("OUT_DIR"), "/control_simplify.rs"));
}

#[derive(Clone, Default)]
pub struct ControlSimplifyPass;

impl ControlSimplifyPass {
    pub fn new() -> Self {
        Self
    }
}

crate::register_pass!(ControlSimplifyPass, "control-simplify");

impl Pass for ControlSimplifyPass {
    fn name(&self) -> &'static str {
        "control-simplify"
    }

    fn run(&mut self, op: OpId, context: &Context) -> Result<(), PassError> {}
}
