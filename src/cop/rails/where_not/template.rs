//! Negated SQL-template shapes for Rails/WhereNot.

use std::sync::LazyLock;

use regex::Regex;
use tree_sitter::Node;

use super::ast::{hash_pair_nodes, named_pair_value, node_source, string_content};
use crate::parse::source::SourceFile;

static NOT_EQ_ANONYMOUS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w.]+)\s+(?:!=|<>)\s+\?$").unwrap());
static NOT_IN_ANONYMOUS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^([\w.]+)\s+NOT\s+IN\s+\(\?\)$").unwrap());
static NOT_EQ_NAMED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([\w.]+)\s+(?:!=|<>)\s+:(\w+)$").unwrap());
static NOT_IN_NAMED_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^([\w.]+)\s+NOT\s+IN\s+\(:(\w+)\)$").unwrap());
static IS_NOT_NULL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^([\w.]+)\s+IS\s+NOT\s+NULL$").unwrap());

/// Template text of the plain string node.
pub(super) fn template_text<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    std::str::from_utf8(string_content(source, node)?).ok()
}

/// Capture group 1 of the first matching pattern (`([\w.]+)` column).
fn capture_any(regexes: &[&LazyLock<Regex>], template: &str) -> Option<String> {
    for re in regexes {
        if let Some(caps) = re.captures(template) {
            return Some(caps.get(1)?.as_str().to_string());
        }
    }
    None
}

/// `column != ?` / `column NOT IN (?)` — value from the call arguments.
fn anonymous_extract(
    source: &SourceFile,
    template: &str,
    value_node: Option<Node<'_>>,
) -> Option<(String, String)> {
    let column = capture_any(&[&NOT_EQ_ANONYMOUS_RE, &NOT_IN_ANONYMOUS_RE], template)?;
    Some((column, node_source(source, value_node?)))
}

/// `column != :name` / `column NOT IN (:name)` — value from the hash.
fn named_extract(
    source: &SourceFile,
    template: &str,
    value_node: Option<Node<'_>>,
) -> Option<(String, String)> {
    let column = capture_any(&[&NOT_EQ_NAMED_RE, &NOT_IN_NAMED_RE], template)?;
    let pairs = hash_pair_nodes(value_node?)?;
    let value = named_pair_value(source, &pairs, column.as_bytes())?;
    Some((column, value))
}

/// `column IS NOT NULL`.
fn not_null_extract(template: &str) -> Option<(String, String)> {
    let caps = IS_NOT_NULL_RE.captures(template)?;
    Some((caps[1].to_string(), "nil".to_string()))
}

/// `(column, value)` per the reference `extract_column_and_value`.
pub(super) fn extract(
    source: &SourceFile,
    template: &str,
    value_node: Option<Node<'_>>,
) -> Option<(String, String)> {
    let found = anonymous_extract(source, template, value_node)
        .or_else(|| named_extract(source, template, value_node))
        .or_else(|| not_null_extract(template))?;
    let column = &found.0;
    (column.matches('.').count() <= 1).then_some(())?;
    Some(found)
}

pub(super) fn good_method(dot: &str, column: &str, value: &str) -> String {
    if let Some((table, inner)) = column.split_once('.') {
        format!("where{dot}not({table}: {{ {inner}: {value} }})")
    } else {
        format!("where{dot}not({column}: {value})")
    }
}
