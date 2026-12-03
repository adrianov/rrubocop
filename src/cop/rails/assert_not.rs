//! Rails/AssertNot — prefer `assert_not` over `assert !`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AssertNot;

const MSG: &str = "Prefer `assert_not` over `assert !`.";

fn unary_bang_arg(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node).first().is_some_and(|first| {
        first.kind() == "unary" && node_bytes(source, *first).starts_with(b"!")
    })
}

fn skip_spaces(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i] == b' ' {
        i += 1;
    }
    i
}

fn strip_assert_bang(rest: &[u8]) -> Option<(u8, &[u8])> {
    let (sep, after_sep) = rest.split_first()?;
    if *sep != b'(' && *sep != b' ' {
        return None;
    }
    let i = skip_spaces(after_sep, 0);
    if i >= after_sep.len() || after_sep[i] != b'!' {
        return None;
    }
    Some((*sep, &after_sep[skip_spaces(after_sep, i + 1)..]))
}

fn corrected_source(source: &str) -> String {
    // RuboCop: source.gsub(/^assert(\(| ) *! */, 'assert_not\\1')
    let bytes = source.as_bytes();
    if !bytes.starts_with(b"assert") {
        return source.to_string();
    }
    let Some((sep, tail)) = strip_assert_bang(&bytes[b"assert".len()..]) else {
        return source.to_string();
    };
    let mut out = String::from("assert_not");
    out.push(sep as char);
    out.push_str(std::str::from_utf8(tail).unwrap_or(""));
    out
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if call_method_name(source, node) != Some(b"assert") || !unary_bang_arg(source, node) {
        return None;
    }
    Some(
        Hit::node(node, MSG.to_string()).edit(
            node.start_byte(),
            node.end_byte(),
            corrected_source(&String::from_utf8_lossy(node_bytes(source, node))),
        ),
    )
}

impl Cop for AssertNot {
    fn name(&self) -> &'static str {
        "Rails/AssertNot"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/test/**/*"]
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"assert"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AssertNot, "cops/rails/assert_not");
}
