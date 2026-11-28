use std::{
    hash::{Hash, Hasher},
    sync::Arc,
};

use tir_egglog::{BaseValue, Value};

use super::Context;
use crate::attributes::AttributeValue;

#[derive(Clone, Debug)]
struct Payload {
    key: Key,
    value: Arc<AttributeValue>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    Native(u32),
    Integer {
        width: u64,
        bits: tir_egglog::sort::BigInt,
    },
}

impl PartialEq for Payload {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Payload {}

impl Hash for Payload {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl BaseValue for Payload {}

pub(super) fn encode(context: &Context, value: AttributeValue) -> Value {
    let id = context.mint();
    let engine = context.engine();
    let db = engine.database();
    let payload = db.base(Payload {
        key: Key::Native(id),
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

pub(super) fn decode_integer_literal(
    width: u64,
    bits: &tir_egglog::sort::BigInt,
) -> Option<AttributeValue> {
    let printed = bits.to_string();
    let magnitude = printed
        .trim_start_matches('-')
        .parse::<tir_adt::APInt>()
        .ok()?;
    let mut value = tir_adt::APInt::from_limbs(width, &magnitude.limbs()).with_signed(true);
    if bits.is_negative() {
        value = value.neg();
    }
    Some(AttributeValue::from_int(&value))
}

pub(super) fn literal(
    context: &tir_egglog::PrimCtx<'_>,
    width: i64,
    bits: tir_egglog::sort::BigInt,
) -> Option<i64> {
    let width = u64::try_from(width).ok()?;
    let value = decode_integer_literal(width, &bits)?;
    Some(i64::from(
        context
            .base(Payload {
                key: Key::Integer { width, bits },
                value: Arc::new(value),
            })
            .raw(),
    ))
}
