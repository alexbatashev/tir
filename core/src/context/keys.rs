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
}

pub(super) fn install(engine: &mut EGraph) -> Result<Keys, Error> {
    let db = engine.database_mut();
    let operation = ir_program::table_operation(db)?;
    let region = ir_program::table_region(db)?;
    let block = ir_program::table_block(db)?;
    let value = ir_program::table_value(db)?;
    Ok(Keys {
        operation: Key::new(db, operation),
        region: Key::new(db, region),
        block: Key::new(db, block),
        value: Key::new(db, value),
    })
}
