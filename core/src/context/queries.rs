use tir_egglog::LocalTable;

use super::{Context, ir_program};

pub(super) fn reader_at(context: &Context) -> LocalTable {
    let mut engine = context.engine();
    ir_program::structural_scope(engine.database_mut())
        .expect(stringify!(IR structural scope))
        .table_reader_at()
        .clone()
}

pub(super) fn depends_on(context: &Context) -> LocalTable {
    let mut engine = context.engine();
    ir_program::structural_scope(engine.database_mut())
        .expect(stringify!(IR structural scope))
        .table_depends_on()
        .clone()
}

impl Context {
    pub(crate) fn containing_regions(&self, operation: crate::OpId) -> Vec<crate::RegionId> {
        let readers = reader_at(self);
        let mut engine = self.engine();
        let db = engine.database_mut();
        let table = readers.id(db).expect(stringify!(live reader table));
        let index = db.add_kept_index(table, &[0], &[]);
        let key = [db.base(i64::from(operation.raw()))];
        db.listed(index, &key)
            .map(|r| crate::RegionId::new(db.base_value::<i64>(r[1]) as u32))
            .collect()
    }
}
