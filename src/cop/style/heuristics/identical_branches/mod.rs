//! Style/IdenticalConditionalBranches — identical heads/tails across branches.

mod collect;

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

use collect::{case_branches, if_branches, is_elsif};

/// Duplicated expression nodes to report (one per branch).
pub fn identical_branch_nodes<'a>(source: &SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let branches = branch_list(node)?;
    if let Some(nodes) = dup_ends(source, &branches, End::Tail) {
        return Some(nodes);
    }
    if last_child_of_parent(node) && branches.iter().any(|b| single_child_branch(*b)) {
        return None;
    }
    dup_ends(source, &branches, End::Head)
}

fn branch_list<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    if node.kind() == "if" && is_elsif(node) {
        return None;
    }
    let branches = match node.kind() {
        "if" | "unless" | "conditional" => if_branches(node),
        "case" => case_branches(node),
        _ => return None,
    };
    if branches.len() < 2 || branches.iter().any(Option::is_none) {
        return None;
    }
    Some(branches.into_iter().flatten().collect())
}

#[allow(dead_code)]
pub fn matches_identical_conditional_branches(
    source: &SourceFile,
    node: Node<'_>,
    _config: &CopConfig,
) -> bool {
    identical_branch_nodes(source, node).is_some()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Head,
    Tail,
}

fn dup_ends<'a>(
    source: &SourceFile,
    branches: &[Node<'a>],
    which: End,
) -> Option<Vec<Node<'a>>> {
    let exprs: Vec<Node<'a>> = branches
        .iter()
        .map(|b| match which {
            End::Head => head(*b),
            End::Tail => tail(*b),
        })
        .collect();
    same_source(source, &exprs).then_some(exprs)
}

fn head(node: Node<'_>) -> Node<'_> {
    body_stmts(node).into_iter().next().unwrap_or(node)
}

fn tail(node: Node<'_>) -> Node<'_> {
    body_stmts(node).into_iter().last().unwrap_or(node)
}

fn body_stmts(node: Node<'_>) -> Vec<Node<'_>> {
    let kids = named_non_comments(node);
    if matches!(node.kind(), "begin" | "then" | "else") {
        return expand_body(kids, node);
    }
    if kids.len() == 1 && kids[0].kind() == "begin" {
        return body_stmts(kids[0]);
    }
    vec![node]
}

fn expand_body<'a>(kids: Vec<Node<'a>>, node: Node<'a>) -> Vec<Node<'a>> {
    if kids.len() == 1 && kids[0].kind() == "begin" {
        return body_stmts(kids[0]);
    }
    if kids.is_empty() {
        vec![node]
    } else {
        kids
    }
}

fn named_non_comments(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|n| !matches!(n.kind(), "comment"))
        .collect()
}

fn single_child_branch(branch: Node<'_>) -> bool {
    body_stmts(branch).len() <= 1
}

fn last_child_of_parent(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return true;
    };
    let mut cur = parent.walk();
    parent.named_children(&mut cur).last().map(|n| n.id()) == Some(node.id())
}

fn same_source(source: &SourceFile, nodes: &[Node<'_>]) -> bool {
    let Some(first) = nodes.first() else {
        return false;
    };
    let first_bytes = node_bytes(source, *first);
    !first_bytes.is_empty()
        && nodes
            .iter()
            .all(|b| node_bytes(source, *b) == first_bytes)
}
