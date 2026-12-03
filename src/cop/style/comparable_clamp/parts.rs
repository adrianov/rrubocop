use tree_sitter::Node;

use super::if_form::{high_low_bounds, low_high_bounds};
use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

pub(super) struct ClampParts {
    pub x: String,
    pub min: String,
    pub max: String,
}

pub(super) fn clamp_parts(source: &SourceFile, node: Node<'_>) -> Option<ClampParts> {
    let elsif = if_elsif(node)?;
    let (x, then_t, elsif_t, then_cond, elsif_cond) = elsif_texts(source, node, elsif)?;
    let (min_s, max_s) = low_high_bounds(source, then_cond, elsif_cond, &x, &then_t, &elsif_t)
        .or_else(|| high_low_bounds(source, then_cond, elsif_cond, &x, &then_t, &elsif_t))?;
    Some(ClampParts {
        x: x.trim().to_string(),
        min: min_s,
        max: max_s,
    })
}

fn if_elsif(node: Node<'_>) -> Option<Node<'_>> {
    let elsif = node.child_by_field_name("alternative")?;
    (elsif.kind() == "elsif").then_some(elsif)
}

fn elsif_texts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    elsif: Node<'a>,
) -> Option<(String, String, String, Node<'a>, Node<'a>)> {
    Some((
        node_text(source, elsif.child_by_field_name("alternative")?),
        node_text(source, node.child_by_field_name("consequence")?),
        node_text(source, elsif.child_by_field_name("consequence")?),
        node.child_by_field_name("condition")?,
        elsif.child_by_field_name("condition")?,
    ))
}