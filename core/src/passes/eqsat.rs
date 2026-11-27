mod publish;
mod session;

#[allow(dead_code)] // The generator emits readers for every CDSL export.
pub(crate) mod generated {
    include!(concat!(env!("OUT_DIR"), "/eqsat.rs"));
}

use tir_egglog::RuleCollection;

use crate::{Context, OpId, Pass, PassError, ValueId};

/// Saturate equalities in a private snapshot of the current IR.
///
/// The pass driver itself lives in CDSL (`core/defs/eqsat/mod.cdsl`); Rust is
/// a thin wrapper constructing a `Session` and invoking the generated driver.
pub struct EqSatPass {
}

impl EqSatPass {
    /// Run the built-in EqSat rules.
    pub fn new() -> Self {
        Self::with_extra_rules([])
    }

    /// Run a custom rule collection. An empty collection performs no rewrites.
    pub fn with_ruleset(rules: RuleCollection) -> Self {
    }

    /// Run the built-in rules together with custom rule collections.
    pub fn with_extra_rules(rules: impl IntoIterator<Item = RuleCollection>) -> Self {
    }
}

impl Default for EqSatPass {
    fn default() -> Self {
        Self::new()
    }
}

crate::register_pass!(EqSatPass, "eqsat");

impl Pass for EqSatPass {
    fn name(&self) -> &'static str {
        "eqsat"
    }

    fn run(&mut self, root_id: OpId, context: &Context) -> Result<(), PassError> {
        // run single program only
    }
}
