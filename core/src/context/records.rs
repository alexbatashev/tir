use tir_egglog::{
    Database, NativeIdentity, Row, Value,
    sort::{PairContainer, VecContainer},
};

use super::{
    Context,
    keys::{Key, Keys},
};
use crate::{BlockId, OpId, RegionId};

#[derive(Clone, Copy)]
pub(super) enum Defines {
    Result(OpId),
    BlockArgument(BlockId),
    RegionPort(RegionId),
}

impl Defines {
    pub(super) fn key(self) -> (&'static str, u32) {
        match self {
            Self::Result(op) => (stringify!(result), op.raw()),
            Self::BlockArgument(block) => (stringify!(block), block.raw()),
            Self::RegionPort(region) => (stringify!(region), region.raw()),
        }
    }
}

pub(super) enum Placement {
    Root,
    Block(BlockId, usize),
    Graph(RegionId, usize),
}

pub(super) trait Record: Sized {
    const KEY: fn(&Keys) -> Key;
    type Cells: AsRef<[Value]>;

    fn decode(db: &Database, id: u32, row: Row<'_>) -> Option<Self>;
    fn encode(self, db: &mut Database, stamp: tir_egglog::TableId) -> Self::Cells;

    fn write(self, context: &Context) {
        let mut engine = context.engine();
        let db = engine.database_mut();
        let row = self.encode(db, context.0.keys.stamp);
        (Self::KEY)(&context.0.keys)
            .replace(db, row.as_ref())
            .unwrap_or_else(|error| std::panic::panic_any(error.to_string()));
    }
}

impl Context {
    pub(super) fn record<R: Record>(&self, id: u32) -> Option<R> {
        let engine = self.0.engine.borrow();
        let db = engine.database();
        R::decode(db, id, (R::KEY)(&self.0.keys).lookup(db, id)?)
    }

    pub(super) fn edit_record<R: Record>(&self, id: u32, edit: impl FnOnce(&mut R)) {
        let mut row = self.record::<R>(id).expect(stringify!(live IR record));
        edit(&mut row);
        row.write(self);
    }

    pub(crate) fn operation_kind(&self, id: OpId) -> Option<NativeIdentity> {
        Some(self.record::<OperationRow>(id.raw())?.kind)
    }
}

pub(super) struct OperationRow {
    pub(super) id: u32,
    pub(super) kind: NativeIdentity,
    pub(super) placement: String,
    pub(super) container: i64,
    pub(super) position: i64,
    pub(super) display: i64,
    pub(super) location: i64,
    pub(super) support: Option<Value>,
}

impl Record for OperationRow {
    type Cells = [Value; 8];
    const KEY: fn(&Keys) -> Key = |keys| keys.operation;

    fn decode(db: &Database, id: u32, row: Row<'_>) -> Option<Self> {
        let origin = db.container_value::<PairContainer>(row[6])?;
        let support = db.container_value::<VecContainer>(origin.data[1])?;
        Some(Self {
            id,
            kind: db.native_identity(row[1])?,
            placement: db.base_value(row[2]),
            container: db.base_value(row[3]),
            position: db.base_value(row[4]),
            display: db.base_value(row[5]),
            location: db.base_value(origin.data[0]),
            support: support.data.first().copied(),
        })
    }

    fn encode(self, db: &mut Database, stamp: tir_egglog::TableId) -> Self::Cells {
        let id = db.base(i64::from(self.id));
        let stamp = db.entry(stamp, &[id]).expect(stringify!(IR entity stamp));
        let support = db.container(VecContainer::new(
            self.support.into_iter().collect(),
            [true, true],
        ));
        let origin = db.container(PairContainer::new(
            vec![db.base(self.location), support],
            [false, true],
        ));
        [
            id,
            db.base(self.kind),
            db.base(self.placement),
            db.base(self.container),
            db.base(self.position),
            db.base(self.display),
            origin,
            stamp,
        ]
    }
}

pub(super) struct RegionRow {
    pub(super) id: u32,
    pub(super) mode: String,
    pub(super) owner: i64,
    pub(super) slot: i64,
    pub(super) entry: i64,
}

impl Record for RegionRow {
    type Cells = [Value; 5];
    const KEY: fn(&Keys) -> Key = |keys| keys.region;

    fn decode(db: &Database, id: u32, row: Row<'_>) -> Option<Self> {
        Some(Self {
            id,
            mode: db.base_value(row[1]),
            owner: db.base_value(row[2]),
            slot: db.base_value(row[3]),
            entry: db.base_value(row[4]),
        })
    }

    fn encode(self, db: &mut Database, _stamp: tir_egglog::TableId) -> Self::Cells {
        [
            db.base(i64::from(self.id)),
            db.base(self.mode),
            db.base(self.owner),
            db.base(self.slot),
            db.base(self.entry),
        ]
    }
}

pub(super) struct BlockRow {
    pub(super) id: u32,
    pub(super) region: i64,
    pub(super) layout: i64,
}

impl Record for BlockRow {
    type Cells = [Value; 3];
    const KEY: fn(&Keys) -> Key = |keys| keys.block;

    fn decode(db: &Database, id: u32, row: Row<'_>) -> Option<Self> {
        Some(Self {
            id,
            region: db.base_value(row[1]),
            layout: db.base_value(row[2]),
        })
    }

    fn encode(self, db: &mut Database, _stamp: tir_egglog::TableId) -> Self::Cells {
        [
            db.base(i64::from(self.id)),
            db.base(self.region),
            db.base(self.layout),
        ]
    }
}

pub(super) struct ValueRow {
    pub(super) id: u32,
    pub(super) ty: i64,
    pub(super) definition: String,
    pub(super) owner: i64,
    pub(super) slot: i64,
    pub(super) declared: i64,
}

impl Record for ValueRow {
    type Cells = [Value; 7];
    const KEY: fn(&Keys) -> Key = |keys| keys.value;

    fn decode(db: &Database, id: u32, row: Row<'_>) -> Option<Self> {
        Some(Self {
            id,
            ty: db.base_value(row[1]),
            definition: db.base_value(row[2]),
            owner: db.base_value(row[3]),
            slot: db.base_value(row[4]),
            declared: db.base_value(row[5]),
        })
    }

    fn encode(self, db: &mut Database, stamp: tir_egglog::TableId) -> Self::Cells {
        let id = db.base(i64::from(self.id));
        let owner = if self.definition == stringify!(result) {
            self.owner
        } else {
            -1
        };
        let stamp = db
            .entry(stamp, &[db.base(owner)])
            .expect(stringify!(IR entity stamp));
        [
            id,
            db.base(self.ty),
            db.base(self.definition),
            db.base(self.owner),
            db.base(self.slot),
            db.base(self.declared),
            stamp,
        ]
    }
}
