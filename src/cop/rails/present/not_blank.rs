//! `!foo.blank?` → `foo.present?`

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::super::util::Hit;
use super::common::{prefer_present, replace_hit, unary_not_call};

pub(super) fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let inner = unary_not_call(source, node, b"blank?")?;
    Some(replace_hit(
        node,
        prefer_present(source, inner),
        &node_text(source, node),
    ))
}
