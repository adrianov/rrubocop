//! Per-file traversal state machine for Lint/OutOfRangeRegexpRef.

use tree_sitter::Node;

use crate::cop::Cop;
use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::lint::out_of_range_regexp_ref::OutOfRangeRegexpRef;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::scan::{captures, interpolated, regexp_body};
use super::{in_pattern_regexps, when_regexp_conditions};

/// Methods whose (first) argument is a regexp.
const REGEXP_ARGUMENT_METHODS: &[&[u8]] = &[
    b"=~",
    b"match",
    b"grep",
    b"gsub",
    b"gsub!",
    b"sub",
    b"sub!",
    b"[]",
    b"slice",
    b"slice!",
    b"index",
    b"rindex",
    b"scan",
    b"partition",
    b"rpartition",
    b"start_with?",
    b"end_with?",
];

/// Per-file traversal state (RuboCop `@valid_ref`).
pub(super) struct State {
    pub(super) valid_ref: Option<usize>,
}

impl State {
    fn check_regexp(&mut self, source: &SourceFile, node: Node<'_>) -> Option<usize> {
        if interpolated(node) {
            return None;
        }
        let (named, numbered) = captures(&regexp_body(source, node));
        let valid = if named > 0 { named } else { numbered };
        self.valid_ref = Some(valid);
        Some(valid)
    }

    fn report_nth_ref(
        &self,
        cop: &OutOfRangeRegexpRef,
        source: &SourceFile,
        node: Node<'_>,
        backref: u32,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let Some(valid) = self.valid_ref else {
            return;
        };
        if backref as usize <= valid {
            return;
        }
        let count = match valid {
            0 => "no".to_string(),
            n => n.to_string(),
        };
        let group = if valid == 1 { "group" } else { "groups" };
        let message =
            format!("${backref} is out of range ({count} regexp capture {group} detected).");
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(cop.diagnostic(source, line, col, message));
    }
}

pub(super) fn walk(
    cop: &OutOfRangeRegexpRef,
    state: &mut State,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match node.kind() {
        // `is_named`: anonymous keyword tokens report the literal text as
        // their kind, so the bare `when` / `in` keywords match too.
        "when" if node.is_named() => {
            advance_valid_ref(state, source, when_regexp_conditions(node));
            walk_children(cop, state, source, node, diagnostics);
        }
        "in_clause" if node.is_named() => {
            advance_valid_ref(state, source, in_pattern_regexps(node));
            walk_children(cop, state, source, node, diagnostics);
        }
        "binary" | "element_reference" | "call" | "command" | "command_call" => {
            walk_children(cop, state, source, node, diagnostics);
            send_post_check(state, source, node);
        }
        "global_variable" | "nth_ref" => {
            if let Some(backref) = is_numbered_backref(source, node) {
                state.report_nth_ref(cop, source, node, backref, diagnostics);
            }
        }
        _ => walk_children(cop, state, source, node, diagnostics),
    }
}

/// Valid `$N` bound after a `when` / `in` clause: max capture count across
/// its regexp patterns (none → unknown).
fn advance_valid_ref(state: &mut State, source: &SourceFile, regexps: Vec<Node<'_>>) {
    state.valid_ref = regexps
        .into_iter()
        .map(|re| state.check_regexp(source, re))
        .flatten()
        .max();
}

fn walk_children(
    cop: &OutOfRangeRegexpRef,
    state: &mut State,
    source: &SourceFile,
    node: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut cur = node.walk();
    let children: Vec<Node<'_>> = node.children(&mut cur).collect();
    for child in children {
        walk(cop, state, source, child, diagnostics);
    }
}

/// Post-order dispatch for sends/binaries: regexp side sets the valid ref.
fn send_post_check(state: &mut State, source: &SourceFile, node: Node<'_>) {
    match node.kind() {
        "binary" => binary_match(state, source, node),
        "element_reference" => element_match(state, source, node),
        "call" | "command" | "command_call" => call_match(state, source, node),
        _ => {}
    }
}

/// `=~` chains parse as binary; either side may be the regexp.
fn binary_match(state: &mut State, source: &SourceFile, node: Node<'_>) {
    if anon_operator_bytes(source, node) != b"=~" {
        return;
    }
    let left = node.child_by_field_name("left");
    let right = node.child_by_field_name("right");
    let side = left
        .filter(|l| l.kind() == "regex")
        .or(right.filter(|r| r.kind() == "regex"));
    if let Some(re) = side {
        state.check_regexp(source, re);
    }
}

/// `Dir[/re/]`-style indexing or `str[/re/, …]` argument form.
fn element_match(state: &mut State, source: &SourceFile, node: Node<'_>) {
    let object = node.child_by_field_name("object");
    if let Some(o) = object.filter(|o| o.kind() == "regex") {
        state.check_regexp(source, o);
        return;
    }
    let mut cur = node.walk();
    let arg = node
        .named_children(&mut cur)
        .find(|c| c.kind() == "regex" && Some(c.id()) != object.map(|o| o.id()));
    if let Some(arg) = arg {
        state.check_regexp(source, arg);
    }
}

/// Regexp in a regexp-taking method argument or a `/re/.match(...)` receiver.
fn call_match(state: &mut State, source: &SourceFile, node: Node<'_>) {
    let method = call_method_name(source, node).unwrap_or(b"");
    let receiver = node.child_by_field_name("receiver");
    let first_arg = argument_nodes(node).into_iter().find(|c| c.kind() == "regex");
    if let Some(arg) = first_arg.filter(|_| REGEXP_ARGUMENT_METHODS.contains(&method)) {
        state.check_regexp(source, arg);
    } else if let Some(r) = receiver.filter(|r| r.kind() == "regex") {
        state.check_regexp(source, r);
    }
}

fn anon_operator_bytes(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| !c.is_named())
        .map(|c| node_bytes(source, c).to_vec())
        .unwrap_or_default()
}

fn is_numbered_backref(source: &SourceFile, node: Node<'_>) -> Option<u32> {
    let text = node_bytes(source, node);
    if !matches!(node.kind(), "global_variable" | "nth_ref") || text.first() != Some(&b'$') {
        return None;
    }
    let digits = std::str::from_utf8(&text[1..]).ok()?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}
