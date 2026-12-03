//! Build LinkToBlank offense with autocorrect edits.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::pairs::{blank_target, collect_pairs, has_noopener, pair_key, pair_val_text};

const MSG: &str = "Specify a `:rel` option containing noopener.";

fn string_content<'a>(val: Node<'a>) -> Option<Node<'a>> {
    if val.kind() != "string" {
        return None;
    }
    let mut cur = val.walk();
    val.named_children(&mut cur)
        .find(|n| n.kind() == "string_content")
}

fn append_noopener(source: &SourceFile, rel: Node<'_>) -> Option<Hit> {
    let val = rel.child_by_field_name("value").or_else(|| rel.named_child(1))?;
    let content = string_content(val)?;
    let existing = node_text(source, content);
    Some(
        Hit::node(rel, MSG.to_string()).edit(
            content.start_byte(),
            content.end_byte(),
            format!("{existing} noopener"),
        ),
    )
}

fn quote_of(source: &SourceFile, blank: Node<'_>) -> char {
    blank
        .child_by_field_name("value")
        .or_else(|| blank.named_child(1))
        .map(|v| node_text(source, v))
        .and_then(|t| t.chars().next())
        .unwrap_or('\'')
}

fn insert_rel(source: &SourceFile, blank: Node<'_>) -> Hit {
    let opening = quote_of(source, blank);
    let new_rel = if opening == ':' {
        ", rel: :noopener".to_string()
    } else {
        format!(", rel: {opening}noopener{opening}")
    };
    Hit::node(blank, MSG.to_string()).edit(blank.end_byte(), blank.end_byte(), new_rel)
}

fn rel_pair<'a>(source: &SourceFile, pairs: &[Node<'a>]) -> Option<Node<'a>> {
    pairs
        .iter()
        .copied()
        .find(|p| pair_key(source, *p).as_deref() == Some("rel"))
}

fn offense_with_rel(source: &SourceFile, blank: Node<'_>, rel: Node<'_>) -> Hit {
    append_noopener(source, rel).unwrap_or_else(|| {
        let _ = pair_val_text;
        Hit::node(blank, MSG.to_string())
    })
}

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let pairs = collect_pairs(node);
    let blank = pairs.iter().copied().find(|p| blank_target(source, *p))?;
    if pairs.iter().any(|p| has_noopener(source, *p)) {
        return None;
    }
    Some(match rel_pair(source, &pairs) {
        Some(rel) => offense_with_rel(source, blank, rel),
        None => insert_rel(source, blank),
    })
}
