use std::collections::HashMap;
use std::fmt::Write;

use crate::attributes::AttributeValue;
use crate::passes::eqsat::generated::ir_lowering_Expr as Expr;
use crate::utils::Rng;
use crate::{BlockId, ValueId};

pub struct IRFormatter<'a> {
    w: &'a mut dyn Write,
    padding: usize,
    new_line: bool,
    region_block_numbers: Vec<HashMap<BlockId, u32>>,
    /// Attribute values printed as `#name` because the file defines an alias for
    /// them; see [`print_ir`](crate::print_ir).
    attribute_aliases: Vec<(String, AttributeValue)>,
    /// Set, an unordered region prints one random linearization of its
    /// dependence graph instead of the canonical one; see
    /// [`IRFormatter::shuffle_nodes`].
    shuffle: Option<Rng>,
    type_params: Vec<String>,
    definitions: Vec<(u32, Expr)>,
    printed: Vec<Vec<(u32, Expr)>>,
    display_aliases: Vec<(u32, u32)>,
    next_value: u32,
}

impl<'a> IRFormatter<'a> {
    pub fn new(w: &'a mut dyn Write) -> Self {
        Self {
            w,
            padding: 0,
            new_line: true,
            region_block_numbers: vec![],
            attribute_aliases: vec![],
            shuffle: None,
            type_params: vec![],
            definitions: Vec::new(),
            printed: Vec::new(),
            display_aliases: Vec::new(),
            next_value: 0,
        }
    }

    pub(crate) fn set_definitions(&mut self, mut definitions: Vec<(u32, Expr)>, next_value: u32) {
        definitions.sort_unstable_by_key(|(value, _)| *value);
        self.definitions = definitions;
        self.next_value = next_value;
        self.display_aliases.clear();
    }

    pub(crate) fn definition(&self, value: u32) -> Option<&Expr> {
        let index = self
            .definitions
            .binary_search_by_key(&value, |(id, _)| *id)
            .ok()?;
        Some(&self.definitions[index].1)
    }

    /// The name of a value at a use site. The stable IR identity is unchanged.
    pub fn value_number(&self, value: ValueId) -> u32 {
        let value = match self.definition(value.number()) {
            Some(Expr::Input(source)) => source.raw(),
            _ => value.number(),
        };
        self.display_aliases
            .iter()
            .find_map(|&(alias, target)| (alias == value).then_some(target))
            .unwrap_or(value)
    }

    pub(crate) fn push_definitions(&mut self) {
        self.printed.push(Vec::new());
    }

    pub(crate) fn pop_definitions(&mut self) {
        self.printed.pop();
    }

    pub(crate) fn printed_definition(&self, expr: &Expr) -> Option<u32> {
        self.printed
            .last()?
            .iter()
            .find(|(_, printed)| printed == expr)
            .map(|(id, _)| *id)
    }

    pub(crate) fn alias_printed_value(&mut self, value: u32, previous: u32) {
        self.display_aliases.push((value, previous));
    }

    pub(crate) fn record_definition(&mut self, id: u32, expr: Expr) {
        if let Some(frame) = self.printed.last_mut() {
            frame.push((id, expr));
        }
    }

    pub(crate) fn fresh_printed_value(&mut self) -> Result<u32, std::fmt::Error> {
        let value = self.next_value;
        self.next_value = value.checked_add(1).ok_or(std::fmt::Error)?;
        Ok(value)
    }

    pub(crate) fn token(&mut self, token: char) -> std::fmt::Result {
        let mut bytes = [0; 4];
        self.write(token.encode_utf8(&mut bytes))
    }

    /// Print every unordered region in a random order its dependencies allow,
    /// drawn from `seed`. Parsing the result back assigns ids and insertion
    /// order along that text, so whatever runs on it walks a different order
    /// of the same graph: an oracle for code that must not read either.
    pub fn shuffle_nodes(&mut self, seed: u64) {
        self.shuffle = Some(Rng::new(seed));
    }

    pub(crate) fn shuffle(&mut self) -> Option<&mut Rng> {
        self.shuffle.as_mut()
    }

    /// Name the bound variables of the type terms printed next.
    pub fn set_type_params(&mut self, names: Vec<String>) {
        self.type_params = names;
    }

    pub(crate) fn type_param(&self, index: u32) -> Option<&str> {
        self.type_params.get(index as usize).map(String::as_str)
    }

    pub fn set_attribute_aliases(&mut self, aliases: Vec<(String, AttributeValue)>) {
        self.attribute_aliases = aliases;
    }

    pub(crate) fn attribute_alias(&self, value: &AttributeValue) -> Option<&str> {
        self.attribute_aliases
            .iter()
            .find(|(_, aliased)| aliased == value)
            .map(|(name, _)| name.as_str())
    }

    pub fn push_region_block_numbers(&mut self, numbers: HashMap<BlockId, u32>) {
        self.region_block_numbers.push(numbers);
    }

    pub fn pop_region_block_numbers(&mut self) {
        self.region_block_numbers.pop();
    }

    pub fn region_block_number(&self, block: BlockId) -> u32 {
        self.region_block_numbers
            .last()
            .and_then(|numbers| numbers.get(&block).copied())
            .unwrap_or_else(|| block.number())
    }

    /// Whether the next write opens a line, so a caller can choose between
    /// `{` and ` {`.
    pub fn at_line_start(&self) -> bool {
        self.new_line
    }

    pub fn push(&mut self) {
        self.padding += 1;
    }

    pub fn pop(&mut self) {
        assert_ne!(self.padding, 0);
        self.padding -= 1;
    }

    pub fn writeln<S: AsRef<str>>(&mut self, s: S) -> Result<(), std::fmt::Error> {
        if self.new_line {
            for _ in 0..self.padding {
                self.w.write_str("  ")?;
            }
        }

        self.w.write_str(s.as_ref())?;
        self.new_line = true;
        self.w.write_char('\n')
    }

    pub fn write<S: AsRef<str>>(&mut self, s: S) -> Result<(), std::fmt::Error> {
        if self.new_line {
            for _ in 0..self.padding {
                self.w.write_str("  ")?;
            }
        }

        self.new_line = s.as_ref().ends_with("\n");
        self.w.write_str(s.as_ref())
    }
}
