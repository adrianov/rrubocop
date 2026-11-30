//! RSpec/SpecFilePathFormat — top-level describe path must match constant (+ method).

mod metadata;
mod path;

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    bare_rspec_call, call_without_block_end, is_example_group, is_top_level_group,
    top_level_groups,
};
use crate::cop::shared::argument_nodes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use self::metadata::ignore_metadata;
use self::path::{path_ends_with, path_pattern};

pub struct SpecFilePathFormat;

impl Cop for SpecFilePathFormat {
    fn name(&self) -> &'static str {
        "RSpec/SpecFilePathFormat"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*_spec.rb"]
    }

    fn default_exclude(&self) -> &'static [&'static str] {
        &["**/spec/routing/**/*"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(class_name) = target_const(source, node) else {
            return;
        };
        let args = argument_nodes(node);
        if ignore_metadata(source, &args[1..], config) {
            return;
        }
        let pattern = path_pattern(source, class_name, args.get(1).copied(), config);
        if path_ends_with(source.path_str(), &pattern) {
            return;
        }
        push_offense(self, source, node, &glob_suffix(&pattern), diagnostics);
    }
}

fn target_const<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let name = bare_rspec_call(source, node)?;
    if !is_example_group(name) || !is_top_level_group(source, node) || !sole_top_level(source, node)
    {
        return None;
    }
    let class_name = argument_nodes(node).into_iter().next()?;
    matches!(class_name.kind(), "constant" | "scope_resolution").then_some(class_name)
}

fn sole_top_level(source: &SourceFile, node: Node<'_>) -> bool {
    let mut p = node.parent();
    while let Some(cur) = p {
        if cur.kind() == "program" {
            return top_level_groups(source, cur).len() == 1;
        }
        p = cur.parent();
    }
    false
}

fn glob_suffix(pattern: &str) -> String {
    pattern
        .replacen(".*", "*", 1)
        .replacen("[^/]*", "*", 1)
        .replacen(r"\.", ".", 1)
}

fn highlight_len(source: &SourceFile, node: Node<'_>) -> usize {
    let send_end = call_without_block_end(node);
    send_end
        .min(
            source.as_bytes()[node.start_byte()..]
                .iter()
                .position(|&b| b == b'\n')
                .map_or(send_end, |i| node.start_byte() + i),
        )
        .saturating_sub(node.start_byte())
}

fn push_offense(
    cop: &SpecFilePathFormat,
    source: &SourceFile,
    node: Node<'_>,
    suffix: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Spec path should end with `{suffix}`."),
    );
    diag.highlight_length = highlight_len(source, node);
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::path::camel_to_snake;

    crate::cop_fixture_tests!(SpecFilePathFormat, "cops/rspec/spec_file_path_format");

    #[test]
    fn camel_to_snake_cases() {
        assert_eq!(camel_to_snake("Caching"), "caching");
        assert_eq!(camel_to_snake("ByRegion"), "by_region");
        assert_eq!(camel_to_snake("HTTPClient"), "http_client");
    }
}
