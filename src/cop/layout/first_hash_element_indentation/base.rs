//! Column the first hash key and closing brace are measured from.

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::cop::layout::first_element_indent::{paren_col, parent_key_col};
use crate::cop::shared;
use crate::parse::source::SourceFile;

pub(super) use crate::cop::layout::first_element_indent::code_before;

#[derive(Clone, Copy)]
pub(super) enum Base {
    AfterParen,
    ParentKey,
    LineStart,
    LeftBrace,
}

impl Base {
    pub(super) fn description(self) -> &'static str {
        match self {
            Self::AfterParen => "the first position after the preceding left parenthesis",
            Self::ParentKey => "the parent hash key",
            Self::LineStart => "the start of the line where the left curly brace is",
            Self::LeftBrace => "the position of the opening brace",
        }
    }

    pub(super) fn brace_message(self) -> &'static str {
        match self {
            Self::AfterParen => {
                "Indent the right brace the same as the first position after the preceding left parenthesis."
            }
            Self::ParentKey => "Indent the right brace the same as the parent hash key.",
            Self::LineStart => {
                "Indent the right brace the same as the start of the line where the left brace is."
            }
            Self::LeftBrace => "Indent the right brace the same as the left brace.",
        }
    }
}

pub(super) fn braced(source: &SourceFile, hash: Node<'_>) -> bool {
    source.as_bytes().get(hash.start_byte()) == Some(&b'{')
}

pub(super) fn hash_pairs<'a>(hash: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = hash.walk();
    hash.named_children(&mut cur)
        .filter(|n| n.kind() == "pair")
        .collect()
}

pub(super) fn closing_brace(hash: Node<'_>) -> Option<Node<'_>> {
    let mut cur = hash.walk();
    hash.children(&mut cur)
        .find(|c| !c.is_named() && c.kind() == "}")
}

pub(super) fn indent_base(
    source: &SourceFile,
    hash: Node<'_>,
    config: &CopConfig,
) -> (usize, Base) {
    let style = config.get_str("EnforcedStyle", "special_inside_parentheses");
    if style == "align_braces" {
        return (shared::node_col(source, hash), Base::LeftBrace);
    }
    if let Some(col) = parent_key_col(source, hash) {
        return (col, Base::ParentKey);
    }
    if style == "special_inside_parentheses" {
        if let Some(col) = paren_col(source, hash, config) {
            return (col + 1, Base::AfterParen);
        }
    }
    (
        shared::line_indent(source, hash.start_byte()),
        Base::LineStart,
    )
}

fn pair_colon(pair: Node<'_>) -> bool {
    let mut cur = pair.walk();
    pair.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == ":")
}

fn key_len(pair: Node<'_>) -> Option<usize> {
    let key = pair.child_by_field_name("key")?;
    Some(key.end_byte() - key.start_byte())
}

pub(super) fn separator_offset(pairs: &[Node<'_>], config: &CopConfig) -> usize {
    let Some(first) = pairs.first() else {
        return 0;
    };
    let style_key = if pair_colon(*first) {
        "EnforcedColonStyle"
    } else {
        "EnforcedHashRocketStyle"
    };
    if config.get_str(style_key, "key") != "separator" {
        return 0;
    }
    let Some(first_len) = key_len(*first) else {
        return 0;
    };
    pairs
        .iter()
        .filter_map(|p| key_len(*p))
        .max()
        .unwrap_or(0)
        .saturating_sub(first_len)
}
