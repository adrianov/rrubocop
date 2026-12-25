//! Event collector for Lint/ShadowedArgument: one walk per method/block
//! scope gathering parameter declarations, reads and writes.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{ArgInfo, Event, PARAM_CONTAINERS};
use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

mod assign;
mod reads;

/// Reference conditionals (`Node#conditional?`, `block`, `rescue`) mapped onto
/// tree-sitter kinds, including the modifier spellings the parser AST folds
/// into plain `if`/`while` nodes.
const BRANCH_KINDS: [&str; 11] = [
    "if",
    "unless",
    "while",
    "until",
    "case",
    "while_modifier",
    "until_modifier",
    "if_modifier",
    "unless_modifier",
    "rescue",
    "rescue_modifier",
];
const BLOCK_KINDS: [&str; 2] = ["block", "do_block"];

pub(super) struct Collector<'a> {
    source: &'a SourceFile,
    args: &'a [ArgInfo],
    names: HashSet<String>,
    method_scope: bool,
    /// The scope being analyzed: the ancestor walk in `parent_is_branch`
    /// stops here, not at the nearest enclosing scope.
    scope_id: usize,
    pub(super) events: Vec<Event>,
}

/// One resolved parameter binding: name plus its span.
type Param = (String, usize, usize);

fn param_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "identifier" => Some(node_text_of(source, node)),
        "optional_parameter"
        | "keyword_parameter"
        | "block_parameter"
        | "splat_parameter"
        | "hash_splat_parameter" => node
            .children(&mut node.walk())
            .find(|c| c.kind() == "identifier")
            .map(|c| node_text_of(source, c)),
        _ => None,
    }
}

fn node_text_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

fn record_param(slot: &mut Vec<Param>, name: String, node: Node<'_>) {
    slot.push((name, node.start_byte(), node.end_byte()));
}

/// Anonymous or wrapped param: bind inner identifiers.
fn bind_wrapped_params(
    source: &SourceFile,
    child: Node<'_>,
    seen_semicolon: bool,
    params: &mut Vec<Param>,
    locals: &mut Vec<Param>,
) {
    let mut sub = child.walk();
    for inner in child.children(&mut sub) {
        if inner.kind() == "identifier"
            && let Some(n) = param_name(source, inner)
        {
            let slot = if seen_semicolon { &mut *locals } else { &mut *params };
            record_param(slot, n, inner);
        }
    }
}

/// Parameters of a scope plus the position of the `;` in block parameter
/// lists (block locals after it are not arguments).
pub(super) fn split_params(source: &SourceFile, container: Node<'_>) -> (Vec<Param>, Vec<Param>) {
    let mut params = Vec::new();
    let mut locals = Vec::new();
    let mut seen_semicolon = false;
    let mut cur = container.walk();
    for child in container.children(&mut cur) {
        if !child.is_named() {
            seen_semicolon |= child.kind() == ";";
            continue;
        }
        if child.kind() == "block_parameter" {
            // `&blk` is never the shadowed-argument surface; treat its name
            // as a local binding so reads/writes do not count as arg events
            if let Some(n) = param_name(source, child) {
                record_param(&mut locals, n, child);
            }
            continue;
        }
        let Some(name) = param_name(source, child) else {
            bind_wrapped_params(source, child, seen_semicolon, &mut params, &mut locals);
            continue;
        };
        let slot = if seen_semicolon {
            &mut locals
        } else {
            &mut params
        };
        record_param(slot, name, child);
    }
    (params, locals)
}

impl<'a> Collector<'a> {
    pub(super) fn new(
        source: &'a SourceFile,
        args: &'a [ArgInfo],
        method_scope: bool,
        scope_id: usize,
    ) -> Self {
        Self {
            source,
            args,
            names: args.iter().map(|a| a.name.clone()).collect(),
            method_scope,
            scope_id,
            events: Vec::new(),
        }
    }

    fn is_tracked(&self, name: &str, shadow: &HashSet<String>) -> bool {
        self.names.contains(name) && !shadow.contains(name)
    }

    pub(super) fn walk(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        match node.kind() {
            "method" | "singleton_method" => return, // separate scope
            "block" | "do_block" | "lambda" => return self.walk_block(node, shadow),
            "assignment" => return self.collect_assign(node, shadow, false),
            "operator_assignment" => return self.collect_assign(node, shadow, true),
            "for" => return self.walk_for(node, shadow),
            "super" => return self.collect_super(node, shadow),
            "identifier" => return self.collect_identifier(node, shadow),
            "pair" => return self.collect_shorthand_pair(node, shadow),
            "in_pattern" => return,
            _ => {}
        }
        self.walk_children(node, shadow);
    }

    fn walk_block(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        let mut inner = shadow.clone();
        if let Some(container) = node.child_by_field_name("parameters")
            && let (_, locals) = split_params(self.source, container)
        {
            inner.extend(locals.into_iter().map(|(n, _, _)| n));
        }
        self.walk_children(node, &mut inner);
    }

    fn walk_for(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        // for-var rebinds are not part of the reference's branch logic;
        // skip its pattern so the target is not read as a use
        let pattern = node.child_by_field_name("pattern");
        let mut cur = node.walk();
        for child in node.children(&mut cur) {
            if pattern.is_some_and(|p| p.id() == child.id()) {
                continue;
            }
            self.walk(child, shadow);
        }
    }

    fn walk_children(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        let mut cur = node.walk();
        let kids: Vec<Node<'_>> = node.children(&mut cur).collect();
        for child in kids {
            if PARAM_CONTAINERS.contains(&child.kind()) {
                // parameter defaults are evaluated in the enclosing scope
                if let Some(default) = child
                    .children(&mut child.walk())
                    .find(|c| c.child_by_field_name("value").is_some())
                    .and_then(|c| c.child_by_field_name("value"))
                {
                    self.walk(default, shadow);
                }
                continue;
            }
            self.walk(child, shadow);
        }
    }
}

fn ancestors_of(node: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    let mut next = node.parent();
    std::iter::from_fn(move || {
        let cur = next?;
        next = cur.parent();
        Some(cur)
    })
}

fn parent_is_branch(node: Node<'_>, scope_id: usize) -> bool {
    for ancestor in ancestors_of(node) {
        if ancestor.id() == scope_id {
            return false;
        }
        if BRANCH_KINDS.contains(&ancestor.kind()) || BLOCK_KINDS.contains(&ancestor.kind()) {
            return true;
        }
    }
    false
}

fn list_targets(left: Node<'_>) -> Vec<(usize, usize)> {
    let mut sub = left.walk();
    left.children(&mut sub)
        .filter(|c| c.kind() == "identifier")
        .map(|c| (c.start_byte(), c.end_byte()))
        .collect()
}
