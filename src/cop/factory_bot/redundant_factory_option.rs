//! FactoryBot/RedundantFactoryOption — drop `factory:` when it repeats the name.

use tree_sitter::Node;

use super::support::{SPEC_INCLUDE, call_args, pair_key_is};
use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantFactoryOption;

const MSG: &str = "Remove redundant `factory` option.";

fn sym_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    matches!(node.kind(), "simple_symbol" | "symbol" | "bare_symbol").then(|| {
        let raw = node_bytes(source, node);
        raw.strip_prefix(b":").unwrap_or(raw)
    })
}

fn factory_value_name<'a>(source: &'a SourceFile, value: Node<'a>) -> Option<&'a [u8]> {
    if let Some(name) = sym_name(source, value) {
        return Some(name);
    }
    if !matches!(value.kind(), "array" | "symbol_array" | "string_array") {
        return None;
    }
    let mut cur = value.walk();
    let kids: Vec<_> = value
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .collect();
    (kids.len() == 1).then(|| sym_name(source, kids[0])).flatten()
}

fn redundant_pair<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    if call_receiver(node).is_some() || call_method_name(source, node) != Some(b"association") {
        return None;
    }
    let args = call_args(node);
    let assoc = args.first()?.nodes.first().copied()?;
    let assoc_name = sym_name(source, assoc)?;
    args.iter()
        .skip(1)
        .find_map(|arg| matching_factory(source, arg, assoc_name))
}

fn matching_factory<'a>(
    source: &'a SourceFile,
    arg: &crate::cop::factory_bot::support::Arg<'a>,
    assoc_name: &[u8],
) -> Option<Node<'a>> {
    arg.pairs().into_iter().find(|pair| {
        pair_key_is(source, *pair, "factory")
            && pair
                .child_by_field_name("value")
                .and_then(|v| factory_value_name(source, v))
                == Some(assoc_name)
    })
}

fn remove_range(source: &SourceFile, pair: Node<'_>) -> (usize, usize) {
    let bytes = source.as_bytes();
    let mut lo = pair.start_byte();
    while lo > 0 && matches!(bytes[lo - 1], b' ' | b'\t') {
        lo -= 1;
    }
    if lo > 0 && bytes[lo - 1] == b',' {
        lo -= 1;
    }
    (lo, pair.end_byte())
}

impl Cop for RedundantFactoryOption {
    fn name(&self) -> &'static str {
        "FactoryBot/RedundantFactoryOption"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        SPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"association"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(pair) = redundant_pair(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(pair.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.into());
        let (lo, hi) = remove_range(source, pair);
        if push_replace(&mut corrections, lo, hi, "", self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantFactoryOption,
        "cops/factory_bot/redundant_factory_option"
    );
}
