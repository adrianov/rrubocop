//! Gemspec/AttributeAssignment — flag mixed assignment styles for the same
//! gemspec attribute (`spec.attr = v` vs `spec.attr[i] = v`).

use std::collections::BTreeMap;

use tree_sitter::{Node, Tree};

use crate::cop::shared::{call_method_name, call_receiver, for_each_descendant};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::codemap::CodeMap;
use crate::parse::source::SourceFile;

const MSG: &str = "Use consistent style for Gemspec attributes assignment.";

pub struct AttributeAssignment;

impl Cop for AttributeAssignment {
    fn name(&self) -> &'static str {
        "Gemspec/AttributeAssignment"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*.gemspec"]
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &Tree,
        _code_map: &CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let mut source_style: BTreeMap<String, ()> = BTreeMap::new();
        let mut indexed: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
        collect_assignments(source, tree.root_node(), &mut source_style, &mut indexed);

        let mixed: Vec<&String> = source_style
            .keys()
            .filter(|k| indexed.contains_key(*k))
            .collect();
        if mixed.is_empty() {
            return;
        }
        for attr in mixed {
            for &(start, end) in indexed[attr].iter() {
                push_mixed_attr_offense(self, source, start, end, diagnostics);
            }
        }
    }
}

fn push_mixed_attr_offense(
    cop: &AttributeAssignment,
    source: &SourceFile,
    start: usize,
    end: usize,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = highlight_len(source, start, end);
    diagnostics.push(diag);
}

fn collect_assignments(
    source: &SourceFile,
    root: Node<'_>,
    source_style: &mut BTreeMap<String, ()>,
    indexed: &mut BTreeMap<String, Vec<(usize, usize)>>,
) {
    for_each_descendant(root, |node| {
        if node.kind() != "assignment" {
            return;
        }
        let Some(left) = node.child_by_field_name("left") else {
            return;
        };
        match lhs_attribute(source, left) {
            LhsAttr::Plain(name) => {
                source_style.insert(name, ());
            }
            LhsAttr::Indexed(name) => {
                indexed
                    .entry(name)
                    .or_default()
                    .push((node.start_byte(), node.end_byte()));
            }
            LhsAttr::Other => {}
        }
    });
}

enum LhsAttr {
    /// `spec.attr = v`
    Plain(String),
    /// `spec.attr[i] = v`
    Indexed(String),
    Other,
}

fn lhs_attribute(source: &SourceFile, left: Node<'_>) -> LhsAttr {
    match left.kind() {
        "call" => lhs_call_attribute(source, left),
        // `spec.metadata['key'] = v` (tree-sitter: element_reference).
        "element_reference" => lhs_indexed_attribute(source, left),
        _ => LhsAttr::Other,
    }
}

fn lhs_call_attribute(source: &SourceFile, left: Node<'_>) -> LhsAttr {
    let Some(name) = call_method_name(source, left) else {
        return LhsAttr::Other;
    };
    if call_receiver(left).is_none() {
        return LhsAttr::Other;
    }
    let name = name.strip_suffix(b"=").unwrap_or(name);
    LhsAttr::Plain(String::from_utf8_lossy(name).into_owned())
}

fn lhs_indexed_attribute(source: &SourceFile, left: Node<'_>) -> LhsAttr {
    let object = left.child_by_field_name("object");
    let recv = object.or_else(|| left.named_children(&mut left.walk()).next());
    let Some(recv) = recv else {
        return LhsAttr::Other;
    };
    if recv.kind() != "call" || call_receiver(recv).is_none() {
        return LhsAttr::Other;
    }
    match call_method_name(source, recv) {
        Some(name) if !name.ends_with(b"=") => {
            LhsAttr::Indexed(String::from_utf8_lossy(name).into_owned())
        }
        _ => LhsAttr::Other,
    }
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
#[allow(dead_code)]
mod probe {
    //! Temporary node-kind probe — removed before finishing.
    #[test]
    fn dump_kinds() {
        let src = "Gem::Specification.new do |spec|\n  spec.metadata = { 'a' => 'b' }\n  spec.metadata['c'] = 'd'\nend\n";
        let source = crate::parse::source::SourceFile::from_bytes("x.gemspec", src.as_bytes().to_vec());
        let tree = crate::parse::parse_ruby(&source).unwrap();
        fn dump(node: tree_sitter::Node<'_>, depth: usize) {
            println!("{}{} [{}..{}]", "  ".repeat(depth), node.kind(), node.start_byte(), node.end_byte());
            let mut cur = node.walk();
            for c in node.children(&mut cur) {
                dump(c, depth + 1);
            }
        }
        dump(tree.root_node(), 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AttributeAssignment, "cops/gemspec/attribute_assignment");
}
