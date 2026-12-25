//! Style/AccessorGrouping — grouped vs separated `attr_*` declarations.

pub(crate) mod siblings;

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AccessorGrouping;

impl Cop for AccessorGrouping {
    fn name(&self) -> &'static str {
        "Style/AccessorGrouping"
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
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        for attr_macro in siblings::class_send_elements(node) {
            if siblings::is_attribute_accessor(source, attr_macro) {
                check_macro(self, source, node, attr_macro, config, diagnostics);
            }
        }
    }
}

fn check_macro(
    cop: &AccessorGrouping,
    source: &SourceFile,
    scope: Node<'_>,
    attr_macro: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let Some(name) = call_method_name(source, attr_macro) else {
        return;
    };
    let Some(body) = siblings::body_statement(scope) else {
        return;
    };
    let grouped = config.get_str("EnforcedStyle", "grouped") == "grouped";
    if grouped {
        report_grouped(cop, source, attr_macro, body, name, diagnostics);
    } else if argument_nodes(attr_macro).len() > 1 {
        report_separated(cop, source, attr_macro, name, diagnostics);
    }
}

fn report_grouped(
    cop: &AccessorGrouping,
    source: &SourceFile,
    attr_macro: Node<'_>,
    body: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let count = siblings::groupable_count(source, attr_macro, body, name);
    if count <= 1 {
        return;
    }
    let (line, col) = source.offset_to_line_col(attr_macro.start_byte());
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!(
            "Group together all `{}` attributes.",
            String::from_utf8_lossy(name)
        ),
    ));
}

fn report_separated(
    cop: &AccessorGrouping,
    source: &SourceFile,
    attr_macro: Node<'_>,
    name: &[u8],
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(attr_macro.start_byte());
    diagnostics.push(cop.diagnostic(
        source,
        line,
        col,
        format!(
            "Use one attribute per `{}`.",
            String::from_utf8_lossy(name)
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AccessorGrouping, "cops/style/accessor_grouping");
}
