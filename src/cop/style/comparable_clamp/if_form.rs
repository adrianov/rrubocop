use tree_sitter::Node;

use super::cmp_side::cmp_side;
use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::parts;

pub(super) fn clamp_replacement(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let p = parts::clamp_parts(source, node)?;
    Some(format!("{}.clamp({}, {})", p.x, p.min, p.max))
}

pub(super) fn low_high_bounds(
    source: &SourceFile,
    then_cond: Node<'_>,
    elsif_cond: Node<'_>,
    x: &str,
    then_t: &str,
    elsif_t: &str,
) -> Option<(String, String)> {
    match_low(source, then_cond, x, then_t)?;
    match_high(source, elsif_cond, x, elsif_t)?;
    Some((then_t.trim().to_string(), elsif_t.trim().to_string()))
}

pub(super) fn high_low_bounds(
    source: &SourceFile,
    then_cond: Node<'_>,
    elsif_cond: Node<'_>,
    x: &str,
    then_t: &str,
    elsif_t: &str,
) -> Option<(String, String)> {
    match_high(source, then_cond, x, then_t)?;
    match_low(source, elsif_cond, x, elsif_t)?;
    Some((elsif_t.trim().to_string(), then_t.trim().to_string()))
}

fn match_low(source: &SourceFile, cond: Node<'_>, x: &str, body: &str) -> Option<()> {
    let (l, op, r) = cmp_side(source, cond)?;
    match (op, node_text(source, l).trim(), node_text(source, r).trim()) {
        (b"<", a, b) if a == x.trim() && b == body.trim() => Some(()),
        (b">", a, b) if b == x.trim() && a == body.trim() => Some(()),
        _ => None,
    }
}

fn match_high(source: &SourceFile, cond: Node<'_>, x: &str, body: &str) -> Option<()> {
    let (l, op, r) = cmp_side(source, cond)?;
    match (op, node_text(source, l).trim(), node_text(source, r).trim()) {
        (b"<", a, b) if b == x.trim() && a == body.trim() => Some(()),
        (b">", a, b) if a == x.trim() && b == body.trim() => Some(()),
        _ => None,
    }
}
