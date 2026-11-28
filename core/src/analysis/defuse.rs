//! SSA definitions and the register reads and writes of one operation.

use crate::attributes::{AttributeRole, AttributeValue, RegisterAttr};
use crate::backend::{MachineInstruction, regalloc::RegClassId, register_attr};
use crate::schema::{FieldSchema, OP_SCHEMAS};
use crate::{Context, OpHandle, OpId, ValueId};

/// A physical register's architectural view and encoding index.
pub type PhysReg = (RegClassId, u16);

/// The array of physical registers an operation destroys, such as caller-saved registers.
pub const CLOBBERS_ATTR: &str = stringify!(clobbers);
/// The array of additional physical registers an operation reads.
pub const USES_ATTR: &str = stringify!(uses);

/// Ordered SSA and physical register accesses of one operation.
#[derive(Clone, Debug, Default)]
pub struct OpRegs {
    pub defs: Vec<ValueId>,
    pub uses: Vec<ValueId>,
    pub phys_defs: Vec<PhysReg>,
    pub phys_uses: Vec<PhysReg>,
}

/// Read the data ports, physical register literals, and additional register uses and clobbers.
pub fn op_regs(op: &OpHandle) -> OpRegs {
    let mut results: &[FieldSchema] = &[];
    let mut operands: &[FieldSchema] = &[];
    if let Some(kind) = op.context.operation_kind(op.id)
        && let Some(schema) = OP_SCHEMAS
            .iter()
            .find(|schema| (schema.declaration)() == kind)
    {
        results = schema.results;
        operands = schema.operands;
    }

    let physical = |fields: &[FieldSchema], attribute| {
        let mut registers: Vec<_> = fields
            .iter()
            .filter_map(|field| register_attr(op, field.name))
            .collect();
        op.context.with_attr(op.id, attribute, |value| {
            if let AttributeValue::Array(entries) = value {
                registers.extend(entries.iter().filter_map(|entry| match entry {
                    AttributeValue::Register(RegisterAttr::Physical { class, index }) => {
                        Some((*class, *index))
                    }
                    _ => None,
                }));
            }
        });
        registers
    };

    OpRegs {
        defs: op.value_results().into_vec(),
        uses: op.value_operands().into_vec(),
        phys_defs: physical(results, CLOBBERS_ATTR),
        phys_uses: physical(operands, USES_ATTR),
    }
}

/// Include the instruction behavior's fixed registers and reads implied by
/// writes that preserve the rest of a physical register.
pub fn execution_regs(op: &OpHandle) -> OpRegs {
    let mut regs = op_regs(op);
    if let Some(instruction) = op.clone().as_interface::<dyn MachineInstruction>() {
        for implicit in instruction.info().implicit_regs {
            let register = (implicit.class, implicit.index);
            match implicit.role {
                AttributeRole::None => {}
                AttributeRole::Def | AttributeRole::Clobber => regs.phys_defs.push(register),
                AttributeRole::Use => regs.phys_uses.push(register),
                AttributeRole::ReadWrite => {
                    regs.phys_uses.push(register);
                    regs.phys_defs.push(register);
                }
            }
        }
    }
    regs.phys_uses.extend(
        regs.phys_defs
            .iter()
            .copied()
            .filter(|(class, _)| class.view.merge),
    );
    regs
}

/// A live view of SSA definitions nested under an operation.
pub struct DefUse {
    context: Context,
    root: OpId,
}

impl DefUse {
    /// Scope queries to operations nested under `root`.
    pub fn new(context: &Context, root: impl Into<OpId>) -> Self {
        Self {
            context: context.clone(),
            root: root.into(),
        }
    }

    /// The operations nested under the root.
    pub fn ops(&self) -> Vec<OpId> {
        self.context
            .subtree_ops(&[self.root])
            .into_iter()
            .filter(|&op| op != self.root)
            .collect()
    }

    /// The value's defining operation if it belongs to the scope.
    pub fn defs_of(&self, value: u32) -> Vec<OpId> {
        let value = ValueId::from_number(value);
        if !self.context.has_value(value) {
            return Vec::new();
        }
        let Some(def) = self.context.get_value(value).defining_op() else {
            return Vec::new();
        };
        let Some(region) = self.context.region_of_op(def) else {
            return Vec::new();
        };
        self.context
            .op_regions(self.root)
            .into_iter()
            .any(|root| self.context.region_under(region, root))
            .then_some(def)
            .into_iter()
            .collect()
    }
}
