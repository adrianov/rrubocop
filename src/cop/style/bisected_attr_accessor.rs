//! Style/BisectedAttrAccessor — combine `attr_reader` + `attr_writer` for the
//! same attribute into `attr_accessor`.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BisectedAttrAccessor;

const MODIFIERS: &[&[u8]] = &[b"private", b"protected", b"public", b"module_function"];

impl Cop for BisectedAttrAccessor {
    fn name(&self) -> &'static str {
        "Style/BisectedAttrAccessor"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "module", "sclass"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(body) = node.child_by_field_name("body") else {
            return;
        };
        let macros = collect_macros(source, body);
        if macros.is_empty() {
            return;
        }
        let by_visibility = group_by_visibility(source, &macros);
        for (_, group) in &by_visibility {
            let bisected = bisected_names(source, group);
            if bisected.is_empty() {
                continue;
            }
            report_group(self, source, group, &bisected, diagnostics);
        }
    }
}

/// Reader/writer names present in both halves of the visibility group.
fn bisected_names<'a>(source: &'a SourceFile, group: &[Node<'a>]) -> BTreeSet<String> {
    let readers: Vec<&Node<'a>> = group
        .iter()
        .filter(|m| matches!(macro_kind(source, **m), MacroKind::Reader))
        .collect();
    let writers: Vec<&Node<'a>> = group
        .iter()
        .filter(|m| matches!(macro_kind(source, **m), MacroKind::Writer))
        .collect();
    if readers.is_empty() || writers.is_empty() {
        return BTreeSet::new();
    }
    reader_names(source, &readers)
        .intersection(&writer_names(source, &writers))
        .cloned()
        .collect()
}

fn report_group(
    cop: &BisectedAttrAccessor,
    source: &SourceFile,
    group: &[Node<'_>],
    bisected: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for m in group {
        for attr in argument_nodes(*m) {
            let text = attr_text(source, attr);
            if bisected.contains(&text) {
                let (line, col) = source.offset_to_line_col(attr.start_byte());
                diagnostics.push(cop.diagnostic(
                    source,
                    line,
                    col,
                    format!("Combine both accessors into `attr_accessor {text}`."),
                ));
            }
        }
    }
}

enum MacroKind {
    Reader,
    Writer,
    Other,
}

fn macro_kind(source: &SourceFile, node: Node<'_>) -> MacroKind {
    match call_method_name(source, node) {
        Some(b"attr_reader") | Some(b"attr") => MacroKind::Reader,
        Some(b"attr_writer") => MacroKind::Writer,
        _ => MacroKind::Other,
    }
}

fn collect_macros<'a>(source: &SourceFile, body: Node<'a>) -> Vec<Node<'a>> {
    let candidates: Vec<Node<'_>> = if matches!(body.kind(), "call" | "command") {
        vec![body]
    } else {
        let mut cur = body.walk();
        body.children(&mut cur).filter(|c| c.is_named()).collect()
    };
    candidates
        .into_iter()
        .filter(|n| {
            matches!(n.kind(), "call" | "command")
                && call_receiver(*n).is_none()
                && matches!(
                    call_method_name(source, *n),
                    Some(b"attr_reader") | Some(b"attr_writer") | Some(b"attr")
                )
        })
        .collect()
}

/// Name of the last bare visibility modifier before `node` in `body`.
fn visibility_of<'a>(source: &'a SourceFile, node: Node<'_>, body: Node<'_>) -> &'a [u8] {
    let mut cur = body.walk();
    let mut found = None;
    for c in body.children(&mut cur) {
        if !c.is_named() || c.start_byte() >= node.start_byte() {
            continue;
        }
        if is_bare_visibility_modifier(source, c) {
            found = Some(modifier_name(source, c).unwrap_or(b"public"));
        }
    }
    found.unwrap_or(b"public")
}

fn is_bare_visibility_modifier(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        // A bare modifier on its own line parses as a plain `identifier`.
        "identifier" => MODIFIERS.contains(&node_bytes(source, node)),
        "call" | "command" => {
            call_receiver(node).is_none()
                && matches!(
                    call_method_name(source, node),
                    Some(n) if MODIFIERS.contains(&n)
                )
                && argument_nodes(node).is_empty()
        }
        _ => false,
    }
}

fn modifier_name<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    match node.kind() {
        "identifier" => Some(node_bytes(source, node)),
        _ => call_method_name(source, node),
    }
}

fn group_by_visibility<'a>(
    source: &'a SourceFile,
    macros: &[Node<'a>],
) -> BTreeMap<&'a [u8], Vec<Node<'a>>> {
    let mut map: BTreeMap<&'a [u8], Vec<Node<'a>>> = BTreeMap::new();
    for m in macros {
        let parent_body = m.parent();
        let vis = parent_body
            .map(|b| visibility_of(source, *m, b))
            .unwrap_or(b"public");
        map.entry(vis).or_default().push(*m);
    }
    map
}

fn attr_text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn reader_names(source: &SourceFile, readers: &[&Node<'_>]) -> BTreeSet<String> {
    readers
        .iter()
        .flat_map(|m| argument_nodes(**m))
        .map(|a| attr_text(source, a))
        .collect()
}

fn writer_names(source: &SourceFile, writers: &[&Node<'_>]) -> BTreeSet<String> {
    writers
        .iter()
        .flat_map(|m| argument_nodes(**m))
        .map(|a| attr_text(source, a))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BisectedAttrAccessor, "cops/style/bisected_attr_accessor");
}
