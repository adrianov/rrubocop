//! Naming/MemoizedInstanceVariableName — memoized ivar should match method name.
//!
//! Reference: rubocop 1.77.0 Naming/MemoizedInstanceVariableName.
//! Handles `@foo ||= ...` and the `return @foo if defined?(@foo); @foo = ...`
//! guard form, for `def`, `defs`, and `define_method`/`define_singleton_method`
//! blocks.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod guards;

pub struct MemoizedInstanceVariableName;

const INITIALIZE_METHODS: &[&str] = &[
    "initialize",
    "initialize_clone",
    "initialize_copy",
    "initialize_dup",
];

const DYNAMIC_DEFINE_METHODS: &[&[u8]] = &[b"define_method", b"define_singleton_method"];

/// `def` / `defs`, or `define_method(:sym) do ... end` — with the method name.
fn method_definition<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    match node.kind() {
        "method" | "singleton_method" => node
            .child_by_field_name("name")
            .map(|n| (node, node_text(source, n))),
        // `do ... end` blocks parse as `do_block`; brace blocks as `block`.
        "block" | "do_block" => dynamic_define_name(source, node).map(|name| (node, name)),
        _ => None,
    }
}

fn find_definition<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    let mut cur = node.parent();
    while let Some(ancestor) = cur {
        if let Some(found) = method_definition(source, ancestor) {
            return Some(found);
        }
        cur = ancestor.parent();
    }
    None
}

fn dynamic_define_name(source: &SourceFile, block: Node<'_>) -> Option<String> {
    // The `method` field lives on the enclosing `call` node, not on the block.
    let call = if block.kind() == "call" { block } else { block.parent()? };
    let name = call_method_name(source, call)?;
    if !DYNAMIC_DEFINE_METHODS.contains(&name) {
        return None;
    }
    let first = argument_nodes(call).into_iter().next()?;
    dynamic_arg_name(source, first)
}

/// Method name passed to `define_method` — a symbol or a plain string.
fn dynamic_arg_name(source: &SourceFile, first: Node<'_>) -> Option<String> {
    match first.kind() {
        "simple_symbol" => {
            Some(node_text(source, first).strip_prefix(':').unwrap_or("").to_string())
        }
        "string" => {
            let mut cur = first.walk();
            first
                .named_children(&mut cur)
                .find(|c| c.kind() == "string_content")
                .map(|c| node_text(source, c))
        }
        _ => None,
    }
}

fn node_text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

/// `method_name` stripped of trailing `!?=` (RuboCop `delete('!?=')`).
fn clean_name(method_name: &str) -> String {
    method_name
        .chars()
        .filter(|c| !matches!(c, '!' | '?' | '='))
        .collect()
}

fn suggested_var(method_name: &str, style: &str) -> String {
    let m = clean_name(method_name);
    if style == "required" {
        format!("_{m}")
    } else {
        m
    }
}

/// `@_m` accepted (or method already underscored, `@m` verbatim).
fn underscore_variant(m: &str, ivar_name: &str) -> bool {
    ivar_name == format!("_{m}") || (m.starts_with('_') && ivar_name == m)
}

/// RuboCop `matches?` — `ivar_name` is the ivar name without `@`.
fn matches_method(method_name: &str, ivar_name: &str, style: &str) -> bool {
    if INITIALIZE_METHODS.contains(&method_name) {
        return true;
    }
    let m = clean_name(method_name);
    let no_underscore = m.strip_prefix('_').unwrap_or(&m);
    match style {
        "required" => underscore_variant(&m, ivar_name),
        "optional" => {
            ivar_name == m || ivar_name == no_underscore || underscore_variant(&m, ivar_name)
        }
        _ => ivar_name == m || ivar_name == no_underscore,
    }
}

fn memo_message(method_name: &str, var: &str, style: &str) -> String {
    let suggested = suggested_var(method_name, style);
    let var_name = var.strip_prefix('@').unwrap_or(var);
    if style == "required" && !var_name.starts_with('_') {
        format!("Memoized variable `{var}` does not start with `_`. Use `@{suggested}` instead.")
    } else {
        format!(
            "Memoized variable `{var}` does not match method name `{method_name}`. Use `@{suggested}` instead."
        )
    }
}

fn last_named_child(node: Node<'_>) -> Option<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).last()
}

fn check_or_assign(
    cop: &MemoizedInstanceVariableName,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(left) = node
        .child_by_field_name("left")
        .filter(|left| left.kind() == "instance_variable")
    else {
        return;
    };
    let Some((method_node, method_name)) = find_definition(source, node) else {
        return;
    };
    if !is_or_assign(source, node) || !memo_body_site(method_node, node) {
        return;
    }
    let style = config.get_str("EnforcedStyleForLeadingUnderscores", "disallowed");
    report_mismatch(cop, source, left, &method_name, style, diagnostics, corrections);
}

fn is_or_assign(source: &SourceFile, node: Node<'_>) -> bool {
    node.child_by_field_name("operator")
        .is_some_and(|o| node_bytes(source, o) == b"||=")
}

fn memo_body_site(method_node: Node<'_>, node: Node<'_>) -> bool {
    method_node
        .child_by_field_name("body")
        .is_some_and(|body| body == node || last_named_child(body) == Some(node))
}

fn report_mismatch(
    cop: &MemoizedInstanceVariableName,
    source: &SourceFile,
    left: Node<'_>,
    method_name: &str,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let var = node_text(source, left);
    let ivar_name = var.strip_prefix('@').unwrap_or(&var);
    if matches_method(method_name, ivar_name, style) {
        return;
    }
    let (line, column) = line_col_of(source, left);
    report_ivar_offenses(
        cop,
        source,
        &[(line, column, var.as_str())],
        method_name,
        style,
        &[left],
        diagnostics,
        corrections,
    );
}

fn line_col_of(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    source.offset_to_line_col(node.start_byte())
}

#[allow(clippy::too_many_arguments)]
fn report_ivar_offenses(
    cop: &MemoizedInstanceVariableName,
    source: &SourceFile,
    sites: &[(usize, usize, &str)],
    method_name: &str,
    style: &str,
    replace_nodes: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let msg = memo_message(method_name, sites[0].2, style);
    for (index, &(line, column, _)) in sites.iter().enumerate() {
        let mut diag = cop.diagnostic(source, line, column, msg.clone());
        if push_replace(
            &mut corrections,
            replace_nodes[index].start_byte(),
            replace_nodes[index].end_byte(),
            format!("@{}", suggested_var(method_name, style)),
            cop.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

impl Cop for MemoizedInstanceVariableName {
    fn name(&self) -> &'static str {
        "Naming/MemoizedInstanceVariableName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        // RuboCop marks the cop `Safe: false` (memoization pattern is a guess).
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["operator_assignment", "unary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        match node.kind() {
            "operator_assignment" => {
                check_or_assign(self, source, node, config, diagnostics, corrections)
            }
            "unary" => guards::check_defined(self, source, node, config, diagnostics, corrections),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MemoizedInstanceVariableName,
        "cops/naming/memoized_instance_variable_name"
    );

    fn style_config(style: &str) -> CopConfig {
        let mut config = CopConfig::default();
        config.options.insert(
            "EnforcedStyleForLeadingUnderscores".into(),
            serde_yml::Value::String(style.into()),
        );
        config
    }

    #[test]
    fn required_style() {
        let config = style_config("required");
        crate::testutil::assert_cop_offenses_full_with_config(
            &MemoizedInstanceVariableName,
            b"class C\n  def _bar\n    @bar ||= 2\n    ^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@bar` does not start with `_`. Use `@__bar` instead.\n  end\n  def baz\n    @baz ||= 3\n    ^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@baz` does not start with `_`. Use `@_baz` instead.\n  end\nend",
            config.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &MemoizedInstanceVariableName,
            b"class C\n  def foo\n    @_foo ||= 1\n  end\n  def _bar\n    @_bar ||= 2\n  end\nend",
            config.clone(),
        );
    }

    #[test]
    fn optional_style() {
        let config = style_config("optional");
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &MemoizedInstanceVariableName,
            b"class C\n  def foo\n    @_foo ||= 1\n  end\n  def _bar\n    @_bar ||= 2\n  end\n  def baz\n    @baz ||= 3\n  end\nend",
            config.clone(),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &MemoizedInstanceVariableName,
            b"class C\n  define_method(:qux) do\n    @quux ||= 4\n    ^^^^^ Naming/MemoizedInstanceVariableName: Memoized variable `@quux` does not match method name `qux`. Use `@qux` instead.\n  end\nend\n",
            config,
        );
    }

    #[test]
    fn initialize_methods_exempt() {
        crate::testutil::assert_cop_no_offenses_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def initialize\n    @whatever ||= 5\n  end\n  def initialize_dup(other)\n    @other ||= 6\n  end\nend",
        );
    }

    #[test]
    fn guard_form_offense_positions() {
        let mut diags = crate::testutil::run_cop_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def bar\n    return @somethin if defined?(@somethin)\n    @somethin = 1\n  end\nend",
        );
        diags.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
        assert_eq!(diags.len(), 3, "{diags:?}");
        assert_eq!(diags[0].location.line, 3);
        assert_eq!(diags[0].location.column, 11);
        assert_eq!(diags[1].location.line, 3);
        assert_eq!(diags[1].location.column, 33);
        assert_eq!(diags[2].location.line, 4);
        assert_eq!(diags[2].location.column, 4);
    }

    #[test]
    fn method_suffixes_stripped_for_match() {
        crate::testutil::assert_cop_no_offenses_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def foo?\n    @foo ||= 1\n  end\n  def bar!\n    @bar = 2\n  end\nend",
        );
    }

    #[test]
    fn underscore_method_disallowed_style() {
        // `def _bar; @bar ||= ...` is fine under disallowed ([_bar, bar] candidates).
        crate::testutil::assert_cop_no_offenses_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def _bar\n    @bar ||= 2\n  end\nend",
        );
        // ...but `@_bar` under disallowed matches via no_underscore candidate.
        crate::testutil::assert_cop_no_offenses_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def _bar\n    @_bar ||= 2\n  end\nend",
        );
    }

    #[test]
    fn non_target_positions_ignored() {
        crate::testutil::assert_cop_no_offenses_full(
            &MemoizedInstanceVariableName,
            b"class C\n  def foo\n    x.each { @other ||= 1 }\n    @foo = 2\n  end\nend",
        );
    }
}
