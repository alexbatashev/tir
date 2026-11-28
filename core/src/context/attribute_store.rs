use std::{
    hash::{Hash, Hasher},
    sync::Arc,
};

use tir_egglog::{BaseValue, Value};

use super::Context;
use crate::attributes::AttributeValue;

#[derive(Clone, Debug)]
struct Payload {
    id: u32,
    value: Arc<AttributeValue>,
}

impl PartialEq for Payload {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Payload {}

impl Hash for Payload {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

impl BaseValue for Payload {}

pub(super) fn encode(context: &Context, value: AttributeValue) -> Value {
    let engine = context.engine();
    let db = engine.database();
    let payload = db.base(Payload {
        id: context.mint(),
        value: Arc::new(value),
    });
    db.base(i64::from(payload.raw()))
}

pub(super) fn get(context: &Context, handle: Value) -> Arc<AttributeValue> {
    let engine = context.engine();
    let db = engine.database();
    let index =
        u32::try_from(db.base_value::<i64>(handle)).expect(stringify!(valid attribute handle));
    db.base_value::<Payload>(Value::new(index)).value
}

pub(super) fn integer(
    context: &tir_egglog::PrimCtx<'_>,
    handle: i64,
    width: i64,
) -> Option<tir_egglog::sort::BigInt> {
    let index = u32::try_from(handle).ok()?;
    let width = u64::try_from(width).ok()?;
    let payload = context.base_value::<Payload>(Value::new(index));
    let bits = match payload.value.as_ref() {
        AttributeValue::Bool(value) => tir_adt::APInt::new(width, u64::from(*value)),
        AttributeValue::UInt(value) => tir_adt::APInt::new(width, *value),
        value => value.int_at(width)?,
    };
    bits.with_signed(false).to_string().parse().ok()
}
