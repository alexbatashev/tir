use crate::{Context, Error, ExitScope, ExitScopeKind, ExitTarget, NonLocalExit, OpId};

pub fn resolve_exit_target(context: &Context, exit: OpId) -> Result<OpId, Error> {
    let invalid = || Error::VerificationError(stringify!(No enclosing exit target).into());
    let operation = context.get_op(exit);
    let target = operation
        .as_interface::<dyn NonLocalExit>()
        .ok_or_else(invalid)?
        .target();
    context
        .containing_regions(exit)
        .into_iter()
        .filter_map(|region| {
            let owner = context.region_parent_op(region)?;
            let scope = context.get_op(owner).as_interface::<dyn ExitScope>()?;
            let matches = match &target {
                ExitTarget::InnermostLoop => scope.exit_scope() == ExitScopeKind::Loop,
                ExitTarget::InnermostSwitch => scope.exit_scope() == ExitScopeKind::Switch,
                ExitTarget::Label(label) => scope.label().as_ref() == Some(label),
            };
            matches.then_some((region, owner))
        })
        .reduce(|a, b| if context.region_under(b.0, a.0) { b } else { a })
        .map(|(_, owner)| owner)
        .ok_or_else(invalid)
}
