//! Style/ClassAndModuleChildren — nested vs compact namespace definitions.

use tree_sitter::Node;

use crate::cop::style::heuristics::{ClassModuleStyleHit, class_and_module_children_hit};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ClassAndModuleChildren;

const NESTED_MSG: &str = "Use nested module/class definitions instead of compact style.";
const COMPACT_MSG: &str = "Use compact module/class definition instead of nested style.";

impl Cop for ClassAndModuleChildren {
    fn name(&self) -> &'static str {
        "Style/ClassAndModuleChildren"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "module"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = class_and_module_children_hit(source, node, config) else {
            return;
        };
        let name = node.child_by_field_name("name").unwrap_or(node);
        let (line, col) = source.offset_to_line_col(name.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            match hit {
                ClassModuleStyleHit::PreferNested => NESTED_MSG,
                ClassModuleStyleHit::PreferCompact => COMPACT_MSG,
            }
            .to_string(),
        );
        diag.highlight_length = name.end_byte().saturating_sub(name.start_byte()).max(1);
        if hit == ClassModuleStyleHit::PreferNested
            && nest_definition(self, source, node, &mut corrections)
        {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn nest_definition(
    cop: &ClassAndModuleChildren,
    source: &SourceFile,
    node: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    let Some(corr) = corrections.as_mut() else {
        return false;
    };
    let Some(double_colon) = node
        .child_by_field_name("name")
        .and_then(first_double_colon)
    else {
        return false;
    };
    let indent = leading_spaces(source, node);
    let inner = format!("{indent}  ");
    let keyword = node.kind();
    push_corr(
        corr,
        cop,
        double_colon.start_byte(),
        double_colon.end_byte(),
        format!("\n{inner}{keyword} "),
    );
    rewrite_outer_keyword(corr, cop, source, node, keyword);
    push_trailing_end(corr, cop, node, &inner, &indent);
    true
}

fn push_trailing_end(
    corr: &mut Vec<Correction>,
    cop: &ClassAndModuleChildren,
    node: Node<'_>,
    inner: &str,
    indent: &str,
) {
    let Some(end_kw) = end_keyword(node) else {
        return;
    };
    push_corr(
        corr,
        cop,
        end_kw.start_byte(),
        end_kw.end_byte(),
        format!("{inner}end\n{indent}end"),
    );
}

fn push_corr(
    corr: &mut Vec<Correction>,
    cop: &ClassAndModuleChildren,
    start: usize,
    end: usize,
    replacement: String,
) {
    corr.push(Correction {
        start,
        end,
        replacement,
        cop_name: cop.name(),
        cop_index: 0,
    });
}

fn rewrite_outer_keyword(
    corr: &mut Vec<Correction>,
    cop: &ClassAndModuleChildren,
    source: &SourceFile,
    node: Node<'_>,
    keyword: &str,
) {
    let outer = namespace_keyword(source, node);
    if outer == keyword {
        return;
    }
    if let Some(kw) = keyword_node(node) {
        push_corr(corr, cop, kw.start_byte(), kw.end_byte(), outer.to_string());
    }
}

fn first_double_colon(name: Node<'_>) -> Option<Node<'_>> {
    if name.kind() != "scope_resolution" {
        return None;
    }
    let mut walk = name.walk();
    name.children(&mut walk)
        .find(|c| !c.is_named() && c.kind() == "::")
}

fn keyword_node(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named() && matches!(c.kind(), "class" | "module"))
}

fn end_keyword(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .filter(|c| !c.is_named() && c.kind() == "end")
        .last()
}

fn leading_spaces(source: &SourceFile, node: Node<'_>) -> String {
    let (line, _) = source.offset_to_line_col(node.start_byte());
    let Some(start) = source.line_start(line) else {
        return String::new();
    };
    let bytes = source.as_bytes();
    let mut i = start;
    while i < node.start_byte() && matches!(bytes.get(i), Some(b' ' | b'\t')) {
        i += 1;
    }
    String::from_utf8_lossy(&bytes[start..i]).into_owned()
}

fn namespace_keyword<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a str {
    let Some(name) = node.child_by_field_name("name") else {
        return "module";
    };
    let Some(scope) = leftmost_scope(name) else {
        return "module";
    };
    let scope_bytes = &source.as_bytes()[scope.start_byte()..scope.end_byte()];
    let mut prev = node.prev_named_sibling();
    while let Some(sib) = prev {
        if sib.kind() == "class" {
            if let Some(sib_name) = sib.child_by_field_name("name") {
                let sib_bytes = &source.as_bytes()[sib_name.start_byte()..sib_name.end_byte()];
                if sib_bytes == scope_bytes {
                    return "class";
                }
            }
        }
        prev = sib.prev_named_sibling();
    }
    "module"
}

fn leftmost_scope(name: Node<'_>) -> Option<Node<'_>> {
    let mut cur = name;
    while cur.kind() == "scope_resolution" {
        match cur.child_by_field_name("scope") {
            Some(scope) if scope.kind() == "scope_resolution" => cur = scope,
            Some(scope) => return Some(scope),
            None => return None,
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        ClassAndModuleChildren,
        "cops/style/class_and_module_children"
    );
}
