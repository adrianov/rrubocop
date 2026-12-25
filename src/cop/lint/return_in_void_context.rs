//! Lint/ReturnInVoidContext — `return value` in `initialize` / setter methods.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/ReturnInVoidContext.
pub struct ReturnInVoidContext;

/// Returning out of these blocks only exits the block itself.
const SCOPE_CHANGING_METHODS: &[&[u8]] = &[
    b"lambda",
    b"define_method",
    b"define_singleton_method",
];

impl Cop for ReturnInVoidContext {
    fn name(&self) -> &'static str {
        "Lint/ReturnInVoidContext"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["return"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if !returns_value(node) {
            return;
        }
        let Some(def_node) = nearest_method(node) else {
            return;
        };
        let Some(method_name) = void_method_name(source, def_node) else {
            return;
        };
        if inside_scope_changing_block(source, node) {
            return;
        }
        let msg = format!(
            "Do not return a value in `{}`.",
            String::from_utf8_lossy(method_name)
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, msg));
    }
}

fn returns_value(node: Node<'_>) -> bool {
    node.named_child_count() > 0
}

fn nearest_method(node: Node<'_>) -> Option<Node<'_>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        if parent.kind() == "method" {
            return Some(parent);
        }
        current = parent.parent();
    }
    None
}

/// `Some(("initialize", …))` / setter `foo=` — `None` when not a void context.
fn void_method_name<'a>(source: &'a SourceFile, def_node: Node<'_>) -> Option<&'a [u8]> {
    let name = def_node.child_by_field_name("name")?;
    match name.kind() {
        // `def foo=(v)` — the `name` field holds the whole `setter` node.
        "setter" => Some(node_bytes(source, name)),
        _ => (node_bytes(source, name) == b"initialize").then(|| node_bytes(source, name)),
    }
}

fn inside_scope_changing_block(source: &SourceFile, node: Node<'_>) -> bool {
    let mut current = node.parent();
    while let Some(parent) = current {
        if parent.kind() == "block" || parent.kind() == "do_block" {
            let call = parent.parent();
            if call.is_some_and(|c| {
                let name = crate::cop::shared::call_method_name(source, c);
                SCOPE_CHANGING_METHODS.iter().any(|m| Some(*m) == name)
            }) {
                return true;
            }
        }
        current = parent.parent();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ReturnInVoidContext, "cops/lint/return_in_void_context");

    #[test]
    fn no_offense_variants() {
        let src = b"\
def initialize
  foo
  return if bar?
  baz
end
def foo=(bar)
  return
end
def regular
  return 42
end
class C
  def initialize
    x = lambda { return 1 }
    y = define_method(:z) { return 2 }
  end
end
";
        crate::testutil::assert_cop_no_offenses_full(&ReturnInVoidContext, src);
    }
}
