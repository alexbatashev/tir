use crate::BlockHandle;
use crate::RegionHandle;
use std::collections::HashMap;

use crate::{Context, IRFormatter, Operation};

pub fn region_block_numbers(
    region: &RegionHandle,
    context: &Context,
) -> HashMap<crate::BlockId, u32> {
    region
        .iter(context.clone())
        .enumerate()
        .map(|(index, block)| (block.id(), index as u32))
        .collect()
}

pub fn print_block_label(
    fmt: &mut IRFormatter,
    context: &Context,
    block: &BlockHandle,
    index: u32,
) -> Result<(), std::fmt::Error> {
    fmt.write(format!("^bb{index}"))?;

    let args = block.arguments();
    if !args.is_empty() {
        fmt.write("(")?;
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                fmt.write(", ")?;
            }
            fmt.write(format!("%{}: ", arg.id().number()))?;
            context.print_type(arg.ty(), fmt)?;
        }
        fmt.write(")")?;
    }

    let attrs = block.attributes();
    if !attrs.is_empty() {
        fmt.write(" {")?;
        for (i, attr) in attrs.iter().enumerate() {
            if i > 0 {
                fmt.write(", ")?;
            }
            fmt.write(context.resolve(attr.name))?;
            fmt.write(" = ")?;
            attr.value.print(fmt, context)?;
        }
        fmt.write("}")?;
    }

    fmt.writeln(":")?;
    Ok(())
}

pub fn print_region(
    fmt: &mut IRFormatter,
    context: &Context,
    region: &RegionHandle,
) -> Result<(), std::fmt::Error> {
    if region.is_nodes() {
        return print_nodes_region(fmt, context, region);
    }
    let numbers = region_block_numbers(region, context);
    fmt.push_region_block_numbers(numbers);
    fmt.writeln(open_brace(fmt))?;
    fmt.push();
    for (index, block) in region.iter(context.clone()).enumerate() {
        // The entry block is implicit, so its label appears only when needed to
        // carry attributes.
        if index > 0 || !block.attributes().is_empty() {
            print_block_label(fmt, context, &block, index as u32)?;
        }
        fmt.push_definitions();
        for op in block.iter(context.clone()) {
            print_selected(fmt, context, &op)?;
        }
        fmt.pop_definitions();
    }
    fmt.pop();
    fmt.writeln("}")?;
    fmt.pop_region_block_numbers();
    Ok(())
}

fn print_nodes_region(
    fmt: &mut IRFormatter,
    context: &Context,
    region: &RegionHandle,
) -> Result<(), std::fmt::Error> {
    print_nodes_region_with(fmt, context, region, &[], &region.results())
}

/// [`print_region`] for an unordered region whose owner spells part of it
/// itself: `hidden` operations are left out and the `->` line names `results`
/// in place of the region's own. A counted loop prints this way, its parser
/// putting the pinned comparison and increment back.
pub fn print_nodes_region_with(
    fmt: &mut IRFormatter,
    context: &Context,
    region: &RegionHandle,
    hidden: &[crate::OpId],
    results: &[crate::ValueId],
) -> Result<(), std::fmt::Error> {
    let ops = match fmt.shuffle() {
        Some(rng) => crate::region::shuffled_topological_order(context, region.id(), rng),
        None => crate::region::topological_order(context, region.id()),
    }
    .unwrap_or_else(|_| region.op_ids());
    fmt.writeln(open_brace(fmt))?;
    fmt.push();
    fmt.push_definitions();
    for op in ops {
        if !hidden.contains(&op) {
            print_selected(fmt, context, &context.get_op(op))?;
        }
    }
    fmt.pop_definitions();
    fmt.write("->")?;
    if !results.is_empty() {
        fmt.write(" ")?;
        print_value_group(fmt, context, results)?;
    }
    fmt.writeln("")?;
    fmt.pop();
    fmt.writeln("}")?;
    Ok(())
}

use crate::passes::eqsat::generated::ir_lowering_Expr as Expr;

fn print_selected(
    fmt: &mut IRFormatter<'_>,
    context: &Context,
    op: &crate::OpHandle,
) -> std::fmt::Result {
    let results = op.results();
    let [result] = results.as_slice() else {
        return op.clone().as_dyn_op().print(fmt);
    };
    let Some(term) = fmt.definition(result.number()).cloned() else {
        return op.clone().as_dyn_op().print(fmt);
    };
    match term {
        Expr::Input(source) if source.raw() == result.number() => op.clone().as_dyn_op().print(fmt),
        Expr::Input(_) => Ok(()),
        term => match fmt.printed_definition(&term) {
            Some(previous) => {
                fmt.alias_printed_value(result.number(), previous);
                Ok(())
            }
            None => print_definition(fmt, context, result.number(), term),
        },
    }
}

fn printed_operand(
    fmt: &mut IRFormatter<'_>,
    context: &Context,
    term: Expr,
) -> Result<u32, std::fmt::Error> {
    match term {
        Expr::Input(input) => Ok(fmt.value_number(crate::ValueId::from_number(input.raw()))),
        term => match fmt.printed_definition(&term) {
            Some(id) => Ok(id),
            None => {
                let id = fmt.fresh_printed_value()?;
                print_definition(fmt, context, id, term)?;
                Ok(id)
            }
        },
    }
}

fn print_definition(
    fmt: &mut IRFormatter<'_>,
    context: &Context,
    id: u32,
    term: Expr,
) -> std::fmt::Result {
    let ty = match &term {
        Expr::Apply(_, ty, _) | Expr::Integer(ty, _) => *ty,
        Expr::Input(_) => return Err(std::fmt::Error),
    };
    let ty = crate::TypeId::from_number(u32::try_from(ty).map_err(|_| std::fmt::Error)?);
    let args = match &term {
        Expr::Apply(_, _, children) => children
            .iter()
            .cloned()
            .map(|child| printed_operand(fmt, context, child))
            .collect::<Result<Vec<_>, _>>()?,
        _ => Vec::new(),
    };

    fmt.token('%')?;
    fmt.write(id.to_string())?;
    fmt.token(' ')?;
    fmt.token('=')?;
    fmt.token(' ')?;
    match &term {
        Expr::Apply(kind, _, _) => {
            fmt.write(kind.as_str())?;
            for (index, arg) in args.into_iter().enumerate() {
                if index > 0 {
                    fmt.token(',')?;
                }
                fmt.token(' ')?;
                fmt.token('%')?;
                fmt.write(arg.to_string())?;
            }
        }
        Expr::Integer(_, bits) => {
            fmt.write(stringify!(constant))?;
            fmt.token(' ')?;
            fmt.token('{')?;
            fmt.write(stringify!(value))?;
            fmt.token(' ')?;
            fmt.token('=')?;
            fmt.token(' ')?;
            fmt.write(bits.to_string())?;
            fmt.token('}')?;
        }
        Expr::Input(_) => return Err(std::fmt::Error),
    }
    fmt.token(' ')?;
    fmt.token(':')?;
    fmt.token(' ')?;
    context.print_type(ty, fmt)?;
    fmt.token('\n')?;
    fmt.record_definition(id, term);
    Ok(())
}

fn open_brace(fmt: &IRFormatter) -> &'static str {
    if fmt.at_line_start() { "{" } else { " {" }
}

/// Print `%a, %b`.
pub fn print_value_list(
    fmt: &mut IRFormatter<'_>,
    values: &[crate::ValueId],
) -> Result<(), std::fmt::Error> {
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            fmt.write(", ")?;
        }
        fmt.write(format!("%{}", fmt.value_number(*value)))?;
    }
    Ok(())
}

/// Print `%a, %b, %c, %d`: the values of `ids` that are not states, then
/// the states. A region's `->` line is spelled this way; the op reading it
/// puts the states back where its binding wants them.
pub fn print_value_group(
    fmt: &mut IRFormatter<'_>,
    context: &Context,
    ids: &[crate::ValueId],
) -> Result<(), std::fmt::Error> {
    let mut ordered = context.values_among(ids);
    ordered.extend(context.states_among(ids));
    print_value_list(fmt, &ordered)
}

/// Print `%a, %b = ` for an op that produces anything, and nothing for one
/// that does not.
pub fn print_result_prefix(
    fmt: &mut IRFormatter<'_>,
    op: &crate::OpHandle,
) -> Result<(), std::fmt::Error> {
    print_wrapped_values(fmt, &op.results(), "", " = ")
}

/// Print ` state(%c, %d)` for an op observing any state, and nothing otherwise.
pub fn print_state_operands(
    fmt: &mut IRFormatter<'_>,
    op: &crate::OpHandle,
) -> Result<(), std::fmt::Error> {
    print_wrapped_values(fmt, &op.state_operands(), " state(", ")")
}

fn print_wrapped_values(
    fmt: &mut IRFormatter<'_>,
    values: &[crate::ValueId],
    open: &str,
    close: &str,
) -> Result<(), std::fmt::Error> {
    if values.is_empty() {
        return Ok(());
    }
    fmt.write(open)?;
    print_value_list(fmt, values)?;
    fmt.write(close)
}

/// Print an op in the generic form — `%r, %s = dialect.op %a, %b state(%c) {attrs} : ty`
/// followed by its region, if it holds one — which its handle decides in full.
pub fn print_generic(
    fmt: &mut IRFormatter,
    op: &crate::OpHandle,
    name: &str,
) -> Result<(), std::fmt::Error> {
    let context = op.context.clone();
    print_result_prefix(fmt, op)?;
    fmt.write(name)?;
    let operands = op.value_operands();
    if !operands.is_empty() {
        fmt.write(" ")?;
        print_value_list(fmt, &operands)?;
    }
    print_state_operands(fmt, op)?;
    // `operand_segment_sizes` is bookkeeping the operand groups already spell:
    // the generic parser recomputes it from the groups it reads back.
    let segments = context.sym("operand_segment_sizes");
    let attributes: Vec<_> = op
        .attributes()
        .into_iter()
        .filter(|attribute| Some(attribute.name) != segments)
        .collect();
    if !attributes.is_empty() {
        fmt.write(" {")?;
        for (index, attribute) in attributes.iter().enumerate() {
            if index > 0 {
                fmt.write(", ")?;
            }
            fmt.write(context.resolve(attribute.name))?;
            fmt.write(" = ")?;
            attribute.value.print(fmt, &context)?;
        }
        fmt.write("}")?;
    }
    let results = op.value_results();
    if let Some(&result) = results.first() {
        fmt.write(" : ")?;
        context.print_type(context.get_value(result).ty(), fmt)?;
    }
    let regions = op.regions();
    match regions.first() {
        Some(&region) => print_region(fmt, &context, &context.get_region(region)),
        None => fmt.write("\n"),
    }
}

pub fn print_op_region(
    fmt: &mut IRFormatter,
    context: &Context,
    op: &impl Operation,
    index: usize,
) -> Result<(), std::fmt::Error> {
    let region = op.regions().nth(index).unwrap();
    print_region(fmt, context, &region)
}
