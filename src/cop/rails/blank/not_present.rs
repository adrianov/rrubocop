//! `!foo.present?` → `foo.blank?`

use tree_sitter::Node;

use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::{in_blank_method, prefer_blank, replace_hit, unary_not_call};
use crate::cop::shared::node_text;

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let inner = unary_not_call(source, node, b"present?")?;
    if in_blank_method(source, node) {
        return None;
    }
    Some(replace_hit(
        node,
        prefer_blank(source, inner),
        &node_text(source, node),
    ))
}
