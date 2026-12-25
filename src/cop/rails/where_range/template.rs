//! Range SQL-template shapes for Rails/WhereRange.

use std::sync::LazyLock;

use regex::Regex;
use tree_sitter::Node;

use super::ast::{
    hash_pair_nodes, named_pair_value, node_source, parentheses_not_needed, string_content,
};
use crate::parse::source::SourceFile;

static GTEQ_ANONYMOUS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([\w.]+)\s+>=\s+\?\s*$").unwrap());
static LTEQ_ANONYMOUS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([\w.]+)\s+(<=?)\s+\?\s*$").unwrap());
static RANGE_ANONYMOUS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*([\w.]+)\s+>=\s+\?\s+AND\s+([\w.]+)\s+(<=?)\s+\?\s*$").unwrap()
});
static GTEQ_NAMED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([\w.]+)\s+>=\s+:(\w+)\s*$").unwrap());
static LTEQ_NAMED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([\w.]+)\s+(<=?)\s+:(\w+)\s*$").unwrap());
static RANGE_NAMED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*([\w.]+)\s+>=\s+:(\w+)\s+AND\s+([\w.]+)\s+(<=?)\s+:(\w+)\s*$").unwrap()
});

/// Template text of the plain string node.
pub(super) fn template_text<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    std::str::from_utf8(string_content(source, node)?).ok()
}

/// Reference `range_operator`: `<` is exclusive, `<=` inclusive.
fn range_op(comparison: &str) -> &'static str {
    if comparison == "<" {
        "..."
    } else {
        ".."
    }
}

/// Same column on both sides of the AND (regex backreference `\1`).
fn same_column(caps: &regex::Captures<'_>, lhs: usize, rhs: usize) -> bool {
    caps.get(lhs).map(|m| m.as_str()) == caps.get(rhs).map(|m| m.as_str())
}

/// `(column, operator, lhs-node, rhs-node)` for the template.
pub(super) fn extract_parts<'a>(
    source: &SourceFile,
    template: &str,
    values: &[Node<'a>],
    beginless_ok: bool,
) -> Option<(String, &'static str, Option<Node<'a>>, Option<Node<'a>>)> {
    anonymous_parts(template, values, beginless_ok)
        .or_else(|| named_parts(source, template, values, beginless_ok))
}

/// The `?`-placeholder template shapes.
fn anonymous_parts<'a>(
    template: &str,
    values: &[Node<'a>],
    beginless_ok: bool,
) -> Option<(String, &'static str, Option<Node<'a>>, Option<Node<'a>>)> {
    if let Some(caps) = GTEQ_ANONYMOUS_RE.captures(template) {
        return Some((caps[1].to_string(), "..", values.first().map(|n| *n), None));
    }
    if let Some(caps) = LTEQ_ANONYMOUS_RE.captures(template) {
        beginless_ok.then(|| {
            (
                caps[1].to_string(),
                range_op(&caps[2]),
                None,
                values.first().map(|n| *n),
            )
        })
    } else {
        range_anonymous(template, values)
    }
}

/// `col >= ? AND col <[=] ?` — both sides on the same column.
fn range_anonymous<'a>(
    template: &str,
    values: &[Node<'a>],
) -> Option<(String, &'static str, Option<Node<'a>>, Option<Node<'a>>)> {
    let caps = RANGE_ANONYMOUS_RE.captures(template)?;
    if values.len() < 2 || !same_column(&caps, 1, 2) {
        return None;
    }
    Some((
        caps[1].to_string(),
        range_op(&caps[3]),
        values.first().map(|n| *n),
        values.get(1).map(|n| *n),
    ))
}

type Parts<'a> = (String, &'static str, Option<Node<'a>>, Option<Node<'a>>);

/// `col >= :name`.
fn gteq_named<'a>(
    source: &SourceFile,
    pairs: &[Node<'a>],
    template: &str,
) -> Option<Parts<'a>> {
    let caps = GTEQ_NAMED_RE.captures(template)?;
    let lhs = named_pair_value(source, pairs, caps[2].as_bytes())?;
    Some((caps[1].to_string(), "..", Some(lhs), None))
}

/// `col <[=] :name` — beginless/endless open ranges need Ruby >= 2.7.
fn lteq_named<'a>(
    source: &SourceFile,
    pairs: &[Node<'a>],
    template: &str,
    beginless_ok: bool,
) -> Option<Parts<'a>> {
    if !beginless_ok {
        return None;
    }
    let caps = LTEQ_NAMED_RE.captures(template)?;
    let rhs = named_pair_value(source, pairs, caps[3].as_bytes())?;
    Some((caps[1].to_string(), range_op(&caps[2]), None, Some(rhs)))
}

/// `col >= :low AND col <[=] :high` — same column on both sides.
fn range_named<'a>(
    source: &SourceFile,
    pairs: &[Node<'a>],
    template: &str,
) -> Option<Parts<'a>> {
    let caps = RANGE_NAMED_RE.captures(template)?;
    if !same_column(&caps, 1, 3) {
        return None;
    }
    let lhs = named_pair_value(source, pairs, caps[2].as_bytes())?;
    let rhs = named_pair_value(source, pairs, caps[5].as_bytes())?;
    Some((caps[1].to_string(), range_op(&caps[4]), Some(lhs), Some(rhs)))
}

/// The `:name` template shapes — values carry a hash of named captures.
fn named_parts<'a>(
    source: &SourceFile,
    template: &str,
    values: &[Node<'a>],
    beginless_ok: bool,
) -> Option<Parts<'a>> {
    let pairs = hash_pair_nodes(*values.first()?)?;
    gteq_named(source, &pairs, template)
        .or_else(|| lteq_named(source, &pairs, template, beginless_ok))
        .or_else(|| range_named(source, &pairs, template))
}

pub(super) fn value_source(source: &SourceFile, node: Node<'_>) -> String {
    let raw = node_source(source, node);
    if parentheses_not_needed(node) {
        raw
    } else {
        format!("({raw})")
    }
}

/// `(column, range)` per the reference `extract_column_and_value`.
pub(super) fn extract(
    source: &SourceFile,
    template: &str,
    values: &[Node<'_>],
    beginless_ok: bool,
) -> Option<(String, String)> {
    let (column, operator, lhs, rhs) =
        extract_parts(source, template, values, beginless_ok)?;
    let lhs_source = lhs.map(|n| value_source(source, n)).unwrap_or_default();
    let rhs_source = rhs.map(|n| value_source(source, n)).unwrap_or_default();
    (column.matches('.').count() <= 1).then_some(())?;
    Some((column, format!("{lhs_source}{operator}{rhs_source}")))
}

pub(super) fn good_method(method_name: &str, column: &str, value: &str) -> String {
    if let Some((table, inner)) = column.split_once('.') {
        format!("{method_name}({table}: {{ {inner}: {value} }})")
    } else {
        format!("{method_name}({column}: {value})")
    }
}
