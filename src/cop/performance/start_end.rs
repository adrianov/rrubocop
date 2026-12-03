//! Shared check for StartWith / EndWith (regex match anchored to one end).

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta as meta;
use super::util::{Hit, binary_op, dot, emit};

#[derive(Clone, Copy)]
pub enum Side {
    Start,
    End,
}

impl Side {
    fn anchored(self, body: &str, safe: bool) -> bool {
        match self {
            Side::Start => meta::literal_at_start(body, safe),
            Side::End => meta::literal_at_end(body, safe),
        }
    }

    fn drop_anchor(self, body: &str) -> &str {
        match self {
            Side::Start => meta::drop_start_anchor(body),
            Side::End => meta::drop_end_anchor(body),
        }
    }

    fn method(self) -> &'static str {
        match self {
            Side::Start => "start_with?",
            Side::End => "end_with?",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Side::Start => {
                "Use `String#start_with?` instead of a regex match anchored to the beginning of the string."
            }
            Side::End => {
                "Use `String#end_with?` instead of a regex match anchored to the end of the string."
            }
        }
    }
}

fn match_call_parts<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, &'static str)> {
    let [arg] = argument_nodes(node)[..] else {
        return None;
    };
    let method = call_method_name(source, node)?;
    if !matches!(method, b"match" | b"match?") {
        return None;
    }
    let d = if dot(source, node) == "&." {
        "&."
    } else {
        "."
    };
    Some((call_receiver(node)?, arg, d))
}

fn binary_parts<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, &'static str)> {
    (binary_op(source, node) == Some(b"=~")).then_some(())?;
    Some((
        node.child_by_field_name("left")?,
        node.child_by_field_name("right")?,
        ".",
    ))
}

fn sides<'a>(
    source: &SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, &'static str)> {
    if node.kind() == "binary" {
        binary_parts(source, node)
    } else {
        match_call_parts(source, node)
    }
}

/// (receiver node, regexp body, dot) for the four RuboCop patterns.
fn operands<'a>(
    source: &SourceFile,
    node: Node<'a>,
    anchored: &dyn Fn(&str) -> bool,
) -> Option<(Node<'a>, String, &'static str)> {
    let (left, right, d) = sides(source, node)?;
    let regex = |n: Node<'_>| meta::literal_regex_body(source, n).filter(|b| anchored(b));
    match (regex(right), regex(left)) {
        (Some(body), _) => Some((left, body, d)),
        (None, Some(body)) => Some((right, body, d)),
        _ => None,
    }
}

fn rewrite(source: &SourceFile, side: Side, recv: Node<'_>, body: &str, d: &str) -> String {
    let text = meta::interpret_string_escapes(side.drop_anchor(body));
    format!(
        "{}{d}{}({})",
        node_text(source, recv),
        side.method(),
        meta::to_string_literal(&text)
    )
}

pub fn check(
    cop: &dyn Cop,
    side: Side,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let safe = meta::safe_multiline(config);
    let Some((recv, body, d)) = operands(source, node, &|b| side.anchored(b, safe)) else {
        return;
    };
    emit(
        cop,
        source,
        Hit::node(node, side.message().to_string()).edit(
            node.start_byte(),
            node.end_byte(),
            rewrite(source, side, recv, &body, d),
        ),
        diagnostics,
        corrections,
    );
}
