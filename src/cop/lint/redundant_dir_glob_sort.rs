//! Lint/RedundantDirGlobSort — `Dir.glob(...).sort` is redundant on Ruby 3.0+.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, method_node, named_kids, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/RedundantDirGlobSort.
pub struct RedundantDirGlobSort;

const MSG: &str = "Remove redundant `sort`.";

impl Cop for RedundantDirGlobSort {
    fn name(&self) -> &'static str {
        "Lint/RedundantDirGlobSort"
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
        &[b"sort"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 3.0 {
            return;
        }
        let Some(selector) = method_node(node) else {
            return;
        };
        let Some(glob) = call_receiver(node) else {
            return;
        };
        if !dir_glob_call(source, glob) || multiple_arguments(glob) {
            return;
        }
        report(
            self,
            source,
            node,
            selector,
            diagnostics,
            &mut corrections,
        );
    }
}

/// `Dir.glob(x)` or `Dir[x]` (receiver is the `Dir` constant).
fn dir_glob_call(source: &SourceFile, node: Node<'_>) -> bool {
    let recv = if node.kind() == "element_reference" {
        node.child_by_field_name("object")
    } else {
        call_receiver(node)
    };
    if !recv.is_some_and(|r| is_const_named(source, r, b"Dir")) {
        return false;
    }
    match node.kind() {
        "call" => matches!(call_method_name(source, node), Some(b"glob" | b"[]")),
        "element_reference" => true,
        _ => false,
    }
}

fn multiple_arguments(node: Node<'_>) -> bool {
    let args: Vec<Node<'_>> = if node.kind() == "element_reference" {
        let object = node.child_by_field_name("object");
        named_kids(node)
            .into_iter()
            .filter(|a| Some(*a) != object)
            .collect()
    } else {
        crate::cop::shared::argument_nodes(node)
    };
    args.len() >= 2 || args.first().is_some_and(|a| a.kind() == "splat_argument")
}

fn report(
    cop: &RedundantDirGlobSort,
    source: &SourceFile,
    node: Node<'_>,
    selector: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(selector.start_byte());
    diagnostics.push(cop.diagnostic(source, line, col, MSG.to_string()));
    let Some(dot) = dot_token(source, node) else {
        return;
    };
    push_replace(
        corrections,
        dot.start_byte(),
        selector.end_byte(),
        "",
        cop.name(),
    );
}

fn dot_token<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| !c.is_named() && matches!(node_bytes(source, *c), b"." | b"&."))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> CopConfig {
        let mut config = CopConfig::default();
        config
            .options
            .insert("TargetRubyVersion".into(), serde_yml::Value::from(3.0));
        config
    }

    fn assert_offense(src: &str, annotation: &str) {
        let mut annotated = String::new();
        for line in src.lines() {
            annotated.push_str(line);
            annotated.push('\n');
            if !annotation.is_empty() && line.contains(".sort") {
                annotated.push_str(annotation);
                annotated.push('\n');
            }
        }
        crate::testutil::assert_cop_offenses_full_with_config(&RedundantDirGlobSort, annotated.as_bytes(), config());
    }

    #[test]
    fn flags_glob_sort() {
        assert_offense(
            "Dir.glob('./lib/**/*.rb').sort.each { |f| p f }",
            "                          ^^^^^ Lint/RedundantDirGlobSort: Remove redundant `sort`.\n",
        );
    }

    #[test]
    fn flags_index_glob_sort() {
        assert_offense(
            "Dir['x'].sort",
            "         ^^^^^ Lint/RedundantDirGlobSort: Remove redundant `sort`.\n",
        );
    }

    #[test]
    fn no_offense_variants() {
        let src = "\
Dir.glob('./lib/**/*.rb').each { |f| p f }
Dir['x']
Dir.glob(a, b).sort
Dir.glob(*x).sort
x.sort
File.glob('a').sort
";
        crate::testutil::assert_cop_no_offenses_full_with_config(&RedundantDirGlobSort, src.as_bytes(), config());
    }

    #[test]
    fn below_ruby_30_is_silent() {
        let config = CopConfig::default();
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &RedundantDirGlobSort,
            b"Dir.glob('x').sort",
            config,
        );
    }
}
