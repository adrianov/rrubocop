//! Style/SelectByRegexp — `grep`/`grep_v` instead of `select`/`reject` with a regexp match.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod hash;
mod regexp;

use hash::creates_hash;
use regexp::{candidate_names, regexp_body};

pub struct SelectByRegexp;

const RESTRICT: [&[u8]; 4] = [b"select", b"filter", b"find_all", b"reject"];

/// `nil`/cbase-rooted constant read (`Struct`, `::Struct` — not `Foo::Struct`).
fn const_named_cbase(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == name,
        "scope_resolution" => {
            let mut full = Vec::with_capacity(name.len() + 2);
            full.extend_from_slice(b"::");
            full.extend_from_slice(name);
            node_bytes(source, node) == full.as_slice()
        }
        _ => false,
    }
}

fn replacement(method: &[u8], opposite: bool) -> &'static str {
    let base: &str = if method == b"reject" {
        "grep_v"
    } else {
        "grep"
    };
    let opposite_base: &str = if method == b"reject" {
        "grep"
    } else {
        "grep_v"
    };
    if opposite { opposite_base } else { base }
}

fn sole_statement<'a>(block: Node<'a>) -> Option<Node<'a>> {
    let body = match block.kind() {
        "block" => block.child_by_field_name("body"),
        "do_block" => block.child_by_field_name("body"),
        _ => None,
    }?;
    let mut cur = body.walk();
    let stmts: Vec<Node<'_>> = body
        .children(&mut cur)
        .filter(|c| c.is_named() && c.kind() != "comment")
        .collect();
    match stmts.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

fn block_param_name(source: &SourceFile, block: Node<'_>) -> Option<Vec<u8>> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    let names: Vec<Vec<u8>> = params
        .children(&mut cur)
        .filter(|c| c.is_named() && c.kind() == "identifier")
        .map(|c| node_bytes(source, c).to_vec())
        .collect();
    match names.as_slice() {
        [name] => Some(name.clone()),
        // More than one (or non-identifier params) never matches the reference.
        _ => None,
    }
}

fn is_regex(_source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "regex"
}

fn is_lvar(source: &SourceFile, node: Node<'_>, names: &[Vec<u8>]) -> bool {
    node.kind() == "identifier" && names.contains(&node_bytes(source, node).to_vec())
}

fn receiver_blocks_offense(source: &SourceFile, node: Node<'_>) -> bool {
    call_receiver(node).is_some_and(|receiver| receiver_allowed(source, receiver))
}

fn receiver_allowed(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "hash" || const_named_cbase(source, node, b"ENV") || creates_hash(source, node)
}

fn offense_block(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("block")
        .or_else(|| node.child_by_field_name("do_block"))
}

fn offense<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'static str, Option<Node<'a>>)> {
    let method = call_method_name(source, node)?;
    if !RESTRICT.contains(&method) {
        return None;
    }
    let block = offense_block(node)?;
    let body = sole_statement(block)?;
    if receiver_blocks_offense(source, node) {
        return None;
    }
    let names = candidate_names(source, block);
    let (regex, opposite) = regexp_body(source, body, &names)?;
    Some((block, replacement(method, opposite), Some(regex)))
}

fn select_offense(
    cop: &SelectByRegexp,
    source: &SourceFile,
    node: Node<'_>,
    block: Node<'_>,
    replacement: &str,
) -> Diagnostic {
    let method = call_method_name(source, node).unwrap_or(b"select");
    let msg = format!(
        "Prefer `{replacement}` to `{}` with a regexp match.",
        String::from_utf8_lossy(method)
    );
    let span_start = node.start_byte();
    let span_end = block.end_byte();
    let (line, col) = source.offset_to_line_col(span_start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.highlight_length = span_end - span_start;
    diag
}

fn push_regex_correction(
    corr: &mut Vec<Correction>,
    source: &SourceFile,
    node: Node<'_>,
    span_end: usize,
    regex: Node<'_>,
    replacement: &str,
    cop_name: &'static str,
) {
    let selector = node.child_by_field_name("method").unwrap();
    let regex_src =
        String::from_utf8_lossy(&source.as_bytes()[regex.start_byte()..regex.end_byte()])
            .into_owned();
    corr.push(Correction {
        start: selector.start_byte(),
        end: span_end,
        replacement: format!("{replacement}({regex_src})"),
        cop_name,
        cop_index: 0,
    });
}

impl Cop for SelectByRegexp {
    fn name(&self) -> &'static str {
        "Style/SelectByRegexp"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"select", b"filter", b"find_all", b"reject"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((block, replacement, regex)) = offense(source, node) else {
            return;
        };
        let mut diag = select_offense(self, source, node, block, replacement);
        if let (Some(corr), Some(regex)) = (corrections.as_deref_mut(), regex) {
            push_regex_correction(
                corr,
                source,
                node,
                block.end_byte(),
                regex,
                replacement,
                self.name(),
            );
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SelectByRegexp, "cops/style/select_by_regexp");
}
