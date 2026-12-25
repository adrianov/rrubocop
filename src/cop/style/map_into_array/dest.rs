//! Mapping-destination resolution for Style/MapIntoArray: an empty-array
//! initializer sibling (single-use) or an empty `[].tap` block.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, named_kids, node_bytes};
use crate::parse::source::SourceFile;

use super::initializer::{empty_array_rhs, named_elements};

pub enum Target<'a> {
    Assignment(Node<'a>),
    Tap(Node<'a>),
}

pub fn tap_param<'a>(tap_block: Node<'a>) -> Option<Node<'a>> {
    let params = tap_block.child_by_field_name("parameters")?;
    let args: Vec<_> = named_kids(params)
        .into_iter()
        .filter(|c| c.kind() == "identifier")
        .collect();
    match args.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

fn is_assignment_left(_source: &SourceFile, node: Node<'_>) -> bool {
    node.parent()
        .filter(|p| matches!(p.kind(), "assignment" | "operator_assignment"))
        .is_some_and(|p| p.child_by_field_name("left").is_some_and(|l| l.id() == node.id()))
}

/// The initializer assignment immediately preceding `each` in the same
/// container, validated for single-use within the asgn..each region.
fn assignment_target<'a>(
    source: &SourceFile,
    each: Node<'a>,
    dest: &[u8],
) -> Option<Target<'a>> {
    let container = each.parent()?;
    let asgn = sibling_initializer(container, each, source, dest)?;
    if !empty_array_rhs(source, asgn.child_by_field_name("right")?) {
        return None;
    }
    // `dest` must be read exactly once (the push) within asgn..each.
    if !single_use(source, container, asgn, each, dest) {
        return None;
    }
    Some(Target::Assignment(asgn))
}

/// Last `dest = …` assignment before the each, among the each's siblings.
fn sibling_initializer<'a>(
    container: Node<'a>,
    each: Node<'a>,
    source: &SourceFile,
    dest: &[u8],
) -> Option<Node<'a>> {
    let sibs = named_kids(container);
    let idx = sibs.iter().position(|s| s.id() == each.id())?;
    last_initializer(&sibs[..idx], source, dest)
}

fn last_initializer<'a>(sibs: &[Node<'a>], source: &SourceFile, dest: &[u8]) -> Option<Node<'a>> {
    let mut best: Option<Node<'a>> = None;
    for sib in sibs {
        if sib.kind() != "assignment" {
            continue;
        }
        let left = sib.child_by_field_name("left")?;
        if left.kind() == "identifier" && node_bytes(source, left) == dest {
            best = Some(*sib);
        }
    }
    best
}

/// Reads exactly once, assigned at least once, within asgn..each.
fn single_use(source: &SourceFile, container: Node<'_>, asgn: Node<'_>, each: Node<'_>, dest: &[u8]) -> bool {
    let mut reads = 0usize;
    let mut assigns = 0usize;
    count_in_range(
        source,
        container,
        asgn.start_byte(),
        each.end_byte(),
        dest,
        &mut reads,
        &mut assigns,
    );
    reads == 1 && assigns >= 1
}

fn count_in_range(
    source: &SourceFile,
    node: Node<'_>,
    start: usize,
    end: usize,
    dest: &[u8],
    reads: &mut usize,
    assigns: &mut usize,
) {
    if node.start_byte() >= start && node.end_byte() <= end {
        if node.kind() == "identifier" && node_bytes(source, node) == dest {
            if is_assignment_left(source, node) {
                *assigns += 1;
            } else {
                *reads += 1;
            }
        }
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        count_in_range(source, child, start, end, dest, reads, assigns);
    }
}

/// `[].tap { |dest| … each … }` — the each must be the sole statement.
fn tap_target<'a>(source: &SourceFile, each: Node<'a>, dest: &[u8]) -> Option<Target<'a>> {
    let tap_block = tap_block_of(each)?;
    let tap_call = tap_block.parent()?;
    if call_method_name(source, tap_call)? != b"tap" {
        return None;
    }
    if !empty_array_receiver(tap_call) {
        return None;
    }
    let param = tap_param(tap_block)?;
    (node_bytes(source, param) == dest).then_some(Target::Tap(tap_block))
}

/// `{}.tap`-shaped block whose body holds only the each.
fn tap_block_of<'a>(each: Node<'a>) -> Option<Node<'a>> {
    let container = each.parent()?;
    if !matches!(container.kind(), "block_body" | "body_statement") {
        return None;
    }
    if named_kids(container).len() != 1 {
        return None;
    }
    let tap_block = container.parent()?;
    matches!(tap_block.kind(), "block" | "do_block").then_some(tap_block)
}

/// `[]` receiver of the tap call.
fn empty_array_receiver(tap_call: Node<'_>) -> bool {
    tap_call
        .child_by_field_name("receiver")
        .is_some_and(|recv| recv.kind() == "array" && named_elements(recv).is_empty())
}

/// Containers the reference matcher accepts (`{begin kwbegin block} ...`).
const CONTAINER_KINDS: &[&str] = &[
    "program",
    "begin_block",
    "parenthesized_statements",
    "block_body",
    "body_statement",
];

/// Resolve the push destination, validating single use (reference
/// `dest_used_only_for_mapping?` / `offending_empty_array_tap?`).
pub fn resolve<'a>(source: &SourceFile, each: Node<'a>, dest: &[u8]) -> Option<Target<'a>> {
    let container = each.parent()?;
    if !CONTAINER_KINDS.contains(&container.kind()) {
        return None;
    }
    if let Some(tap) = tap_target(source, each, dest) {
        return Some(tap);
    }
    assignment_target(source, each, dest)
}
