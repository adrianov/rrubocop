//! Lint/RefinementImportMethods — `include`/`prepend` inside `refine` blocks.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RefinementImportMethods.
pub struct RefinementImportMethods;

impl Cop for RefinementImportMethods {
    fn name(&self) -> &'static str {
        "Lint/RefinementImportMethods"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"include", b"prepend"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 3.1 {
            return;
        }
        if call_receiver(node).is_some() {
            return;
        }
        if !in_refine_block(source, node) {
            return;
        }
        let Some(selector) = method_node(node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(selector.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, deprecated_message(source, selector)));
    }
}

/// True when the call sits directly inside a `refine Foo do … end` block body.
fn in_refine_block(source: &SourceFile, node: Node<'_>) -> bool {
    let mut parent = node.parent();
    while matches!(parent.map(|p| p.kind()), Some("body_statement")) {
        parent = parent.and_then(|p| p.parent());
    }
    let Some(parent) = parent else {
        return false;
    };
    if parent.kind() != "do_block" {
        return false;
    }
    parent
        .parent()
        .is_some_and(|c| call_method_name(source, c) == Some(b"refine"))
}

fn deprecated_message(source: &SourceFile, selector: Node<'_>) -> String {
    let method = String::from_utf8_lossy(node_bytes(source, selector));
    format!("Use `import_methods` instead of `{method}` because it is deprecated in Ruby 3.1.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> CopConfig {
        let mut config = CopConfig::default();
        config
            .options
            .insert("TargetRubyVersion".into(), serde_yml::Value::from(3.1));
        config
    }

    fn annotated(src: &str) -> String {
        src.replace("include Bar", "include Bar\n    ^^^^^^^ Lint/RefinementImportMethods: Use `import_methods` instead of `include` because it is deprecated in Ruby 3.1.")
            .replace("prepend Baz", "prepend Baz\n    ^^^^^^^ Lint/RefinementImportMethods: Use `import_methods` instead of `prepend` because it is deprecated in Ruby 3.1.")
    }

    #[test]
    fn flags_include_and_prepend_in_refine() {
        let src = "\
module M
  refine Foo do
    include Bar
    prepend Baz
  end
end
";
        crate::testutil::assert_cop_offenses_full_with_config(
            &RefinementImportMethods,
            annotated(src).as_bytes(),
            config(),
        );
    }

    #[test]
    fn no_offense_variants() {
        let src = "\
module M
  refine Foo do
    import_methods Bar
  end
end
class C
  include M
end
refine_something do
  include Bar
end
";
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RefinementImportMethods,
            src.as_bytes(),
            config(),
        );
    }

    #[test]
    fn below_ruby_31_is_silent() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RefinementImportMethods,
            b"refine Foo do\n  include Bar\nend\n",
            CopConfig::default(),
        );
    }
}
