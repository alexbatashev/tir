use smallvec::SmallVec;
use tir_egglog::{Database, EGraph, Error, IndexId, Row, TableId, Value};

use super::ir_program;

#[derive(Clone, Copy)]
pub(super) struct Key {
    table: TableId,
    by_id: IndexId,
}

impl Key {
    fn new(db: &mut Database, table: TableId) -> Self {
        Self {
            table,
            by_id: db.add_kept_index(table, &[0], &[]),
        }
    }

    pub(super) fn lookup(self, db: &Database, id: u32) -> Option<Row<'_>> {
        db.listed_nth(self.by_id, &[db.base(i64::from(id))], 0)
    }

    pub(super) fn replace(self, db: &mut Database, row: &[Value]) -> Result<(), Error> {
        let previous: SmallVec<[SmallVec<[Value; 7]>; 1]> = db
            .listed(self.by_id, &row[..1])
            .filter(|old| !old.values().eq(row.iter().copied()))
            .map(|old| old.values().collect())
            .collect();
        db.insert(self.table, row)?;
        for old in previous {
            db.remove(self.table, &old);
        }
        Ok(())
    }
}

pub(super) struct Keys {
    pub(super) operation: Key,
    pub(super) region: Key,
    pub(super) block: Key,
    pub(super) value: Key,
    pub(super) stamp: TableId,
    pub(super) operand: OperandRef,
}

pub(super) struct OperandRef {
    expr: TableId,
    stamp: TableId,
    by_value: IndexId,
    by_class: IndexId,
}

impl OperandRef {
    pub(super) fn encode(
        &self,
        db: &mut Database,
        value: crate::ValueId,
        support: Option<Value>,
    ) -> Result<Value, Error> {
        let id = db.base(i64::from(value.number()));
        let node = db.entry(self.stamp, &[id])?;
        let owners = db.container(tir_egglog::sort::VecContainer::new(
            support.into_iter().collect(),
            [true, true],
        ));
        let absent = db.base(0_i64);
        db.entry(self.expr, &[id, node, owners, absent, absent])
    }

    pub(super) fn decode(&self, db: &Database, class: Value) -> Option<crate::ValueId> {
        let row = db.listed_nth(self.by_class, &[db.find(class)], 0)?;
        let id = u32::try_from(db.base_value::<i64>(row[0])).ok()?;
        Some(crate::ValueId::from_number(id))
    }

    pub(super) fn classes(&self, db: &Database, value: crate::ValueId) -> Vec<Value> {
        db.listed(self.by_value, &[db.base(i64::from(value.number()))])
            .map(|row| row[5])
            .collect()
    }
}

pub(super) fn install(engine: &mut EGraph) -> Result<Keys, Error> {
    let db = engine.database_mut();
    let operation = ir_program::table_operation(db)?;
    let region = ir_program::table_region(db)?;
    let block = ir_program::table_block(db)?;
    let value = ir_program::table_value(db)?;
    let stamp = ir_program::table_values_node_anchor(db)?;
    let expr = ir_program::table_values_expr_at(db)?;
    Ok(Keys {
        stamp,
        operand: OperandRef {
            expr,
            stamp,
            by_value: db.add_kept_index(expr, &[0], &[]),
            by_class: db.add_kept_index(expr, &[5], &[]),
        },
        operation: Key::new(db, operation),
        region: Key::new(db, region),
        block: Key::new(db, block),
        value: Key::new(db, value),
    })
}

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
pub(super) enum AllocatedKind {
    Operation,
    Result,
}

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
struct Recipe {
    invocation: i64,
    site: i64,
    node: Value,
    kind: AllocatedKind,
}

#[derive(Clone, Debug)]
struct Allocation {
    recipe: Recipe,
    number: std::sync::Arc<std::sync::OnceLock<u32>>,
}

impl Eq for Allocation {}
impl PartialEq for Allocation {
    fn eq(&self, other: &Self) -> bool {
        self.recipe == other.recipe
    }
}
impl std::hash::Hash for Allocation {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.recipe.hash(state);
    }
}
impl tir_egglog::BaseValue for Allocation {}

pub(super) fn allocate(
    ctx: &tir_egglog::PrimCtx<'_>,
    next: &std::sync::atomic::AtomicU32,
    invocation: i64,
    site: i64,
    node: Value,
    kind: AllocatedKind,
) -> u32 {
    let token = ctx.base(Allocation {
        recipe: Recipe {
            invocation,
            site,
            node: ctx.find(node),
            kind,
        },
        number: std::sync::Arc::default(),
    });
    let entry = ctx.base_value::<Allocation>(token);
    *entry
        .number
        .get_or_init(|| next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
}
