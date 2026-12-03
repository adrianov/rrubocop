//! Helpers shared by the FactoryBot cops: RuboCop-style call arguments and reporting.

use tree_sitter::Node;

use crate::cop::Cop;
use crate::cop::shared::{call_receiver, named_kids, node_bytes, push_replace};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

/// One call argument as RuboCop sees it: a node, or the run of braceless
/// `key: value` / `**splat` nodes that RuboCop merges into a single hash.
pub(super) struct Arg<'a> {
    pub nodes: Vec<Node<'a>>,
}

impl<'a> Arg<'a> {
    pub fn start(&self) -> usize {
        self.nodes[0].start_byte()
    }

    pub fn end(&self) -> usize {
        self.nodes[self.nodes.len() - 1].end_byte()
    }

    pub fn bare_hash(&self) -> bool {
        is_bare_pair(self.nodes[0])
    }

    /// `key: value` pairs when the argument is a (braced or braceless) hash.
    pub fn pairs(&self) -> Vec<Node<'a>> {
        let nodes = match self.nodes[0].kind() {
            "hash" => named_kids(self.nodes[0]),
            _ => self.nodes.clone(),
        };
        nodes.into_iter().filter(|n| n.kind() == "pair").collect()
    }

    pub fn is_sym(&self) -> bool {
        let node = self.nodes[0];
        match node.kind() {
            "simple_symbol" => true,
            "delimited_symbol" => !named_kids(node).iter().any(|c| c.kind() == "interpolation"),
            _ => false,
        }
    }
}

fn is_bare_pair(node: Node<'_>) -> bool {
    matches!(node.kind(), "pair" | "hash_splat_argument")
}

/// Arguments of a call, with braceless hash entries merged into one `Arg`.
pub(super) fn call_args(node: Node<'_>) -> Vec<Arg<'_>> {
    let Some(list) = node.child_by_field_name("arguments") else {
        return Vec::new();
    };
    let mut args: Vec<Arg<'_>> = Vec::new();
    for child in named_kids(list) {
        match args.last_mut() {
            Some(prev) if is_bare_pair(child) && prev.bare_hash() => prev.nodes.push(child),
            _ => args.push(Arg { nodes: vec![child] }),
        }
    }
    args
}

/// True when the argument list is wrapped in `(` `)`.
pub(super) fn parenthesized(node: Node<'_>) -> bool {
    node.child_by_field_name("arguments")
        .and_then(|list| list.child(0))
        .is_some_and(|first| first.kind() == "(")
}

/// `recv&.call` is a RuboCop `csend`, which `send` patterns do not match.
pub(super) fn safe_navigation(node: Node<'_>) -> bool {
    call_receiver(node).is_some() && {
        let mut cur = node.walk();
        node.children(&mut cur).any(|c| c.kind() == "&.")
    }
}

/// `pair` whose key is the plain symbol `name` (`name: v` or `:name => v`).
pub(super) fn pair_key_is(source: &SourceFile, pair: Node<'_>, name: &str) -> bool {
    let Some(key) = pair.child_by_field_name("key") else {
        return false;
    };
    let text = node_bytes(source, key);
    match key.kind() {
        "hash_key_symbol" => text == name.as_bytes(),
        "simple_symbol" => text.strip_prefix(b":") == Some(name.as_bytes()),
        _ => false,
    }
}

/// Source text between two byte offsets.
pub(super) fn span(source: &SourceFile, start: usize, end: usize) -> String {
    String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned()
}

/// Push an offense over `start..end` (highlight clipped to its first line)
/// plus the replacement `edit` of `(start, end, text)`.
pub(super) fn report(
    cop: &dyn Cop,
    source: &SourceFile,
    range: (usize, usize),
    message: String,
    edit: (usize, usize, String),
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(range.0);
    let mut diag = cop.diagnostic(source, line, col, message);
    let shown = &source.as_bytes()[range.0..range.1];
    diag.highlight_length = shown
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(shown.len());
    if push_replace(corrections, edit.0, edit.1, edit.2, cop.name()) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}
