use tir_egglog::{ExtractRoot, extract::DEFAULT_COST_MODEL};

use crate::{Context, OpId, Pass, PassError};

#[allow(dead_code)]
pub(crate) mod generated {
    include!(concat!(env!("OUT_DIR"), "/eqsat.rs"));
}

/// Saturate the checked CDSL equations and extract the selected definitions.
#[derive(Default)]
pub struct EqSatPass;

impl EqSatPass {
    pub fn new() -> Self {
        Self
    }
}

crate::register_pass!(EqSatPass, "eqsat");

impl Pass for EqSatPass {
    fn name(&self) -> &'static str {
        "eqsat"
    }

    fn run(&mut self, root: OpId, context: &Context) -> Result<(), PassError> {
        let values: Vec<_> = context
            .subtree_ops(&[root])
            .into_iter()
            .flat_map(|op| context.op_results(op))
            .collect();
        if values.is_empty() {
            return Ok(());
        }

        let mut engine = context.egraph();
        let db = engine.database_mut();
        let invalid = |error: tir_egglog::Error| PassError::InvalidRuleSet(error.to_string());
        let definition = generated::table_definition(db).map_err(invalid)?;
        let evidence = generated::table_evidence(db).map_err(invalid)?;
        let roots: Vec<_> = values
            .into_iter()
            .map(|value| ExtractRoot::Key(definition, vec![db.base(i64::from(value.number()))]))
            .collect();
        generated::run(
            db,
            &roots,
            &[evidence],
            &[
                generated::project(),
                generated::type_evidence(),
                generated::builtin_rewrites(),
            ],
            DEFAULT_COST_MODEL,
        )
        .map_err(invalid)
    }
}
