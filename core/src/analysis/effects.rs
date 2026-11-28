use crate::{
    MemoryRead, MemoryWrite, OpHandle, ResourceEffect, ResourceEffects, ValueId,
    builtin::StateResource,
};

pub use crate::ResourceAccess as Effect;

pub struct Access {
    pub location: ValueId,
    pub value: ValueId,
    pub state: Option<ValueId>,
    pub write: bool,
}

pub fn resource_effect(op: &OpHandle, resource: StateResource) -> Option<ResourceEffect> {
    let interface = op.clone().as_interface::<dyn ResourceEffects>()?;
    interface
        .resource_effects()
        .into_iter()
        .find(|effect| effect.resource == resource)
}

pub fn effect_of(op: &OpHandle) -> Option<Effect> {
    Some(resource_effect(op, StateResource::Memory)?.access)
}

pub fn access_of(op: &OpHandle) -> Option<Access> {
    let (location, value, write) = match op.clone().as_interface::<dyn MemoryWrite>() {
        Some(effect) => (effect.write_location(), effect.written_value(), true),
        None => {
            let effect = op.clone().as_interface::<dyn MemoryRead>()?;
            (effect.read_location(), effect.read_value(), false)
        }
    };
    Some(Access {
        location,
        value,
        write,
        state: observed_state(op),
    })
}

pub fn observed_state(op: &OpHandle) -> Option<ValueId> {
    let effect = resource_effect(op, StateResource::Memory)?;
    effect.observed.into_iter().next()
}

pub fn produced_state(op: &OpHandle) -> Option<ValueId> {
    let effect = resource_effect(op, StateResource::Memory)?;
    effect.produced.into_iter().next()
}
