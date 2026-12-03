//! Autocorrect constant assignment into a class method.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::super::super::util::Hit;

pub(super) fn method_def_hit(
    source: &SourceFile,
    node: Node<'_>,
    left: Node<'_>,
    right: Node<'_>,
    msg: String,
) -> Hit {
    let const_name = node_text(source, left);
    let indent = " ".repeat(source.offset_to_line_col(node.start_byte()).1);
    let body = node_text(source, right);
    let replacement = format!(
        "def self.{}\n{indent}  {body}\n{indent}end",
        const_name.to_lowercase()
    );
    Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), replacement)
}
