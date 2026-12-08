//! Performance/Detect — `detect` instead of `select.first` / `select.last`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::shared::{named_kids, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, block_of, dot, emit_opt, is_call};

pub struct Detect;

const CANDIDATES: &[&[u8]] = &[b"select", b"find_all", b"filter"];

/// How the `select` result is indexed: `first`, `last`, `[0]` or `[-1]`.
struct Pick {
    last: bool,
    index: Option<i64>,
    end: usize,
}

fn index_of(source: &SourceFile, node: Node<'_>) -> Option<Pick> {
    let [arg] = named_kids(node)[1..] else {
        return None;
    };
    let text = node_text(source, arg);
    let value: i64 = matches!(arg.kind(), "integer" | "unary").then(|| text.parse().ok())??;
    matches!(value, 0 | -1).then_some(Pick {
        last: value == -1,
        index: Some(value),
        end: node.end_byte(),
    })
}

fn call_pick(source: &SourceFile, node: Node<'_>) -> Option<Pick> {
    let last = match call_method_name(source, node)? {
        b"first" => false,
        b"last" => true,
        _ => return None,
    };
    let plain = argument_nodes(node).is_empty() && dot(source, node) == ".";
    plain.then_some(Pick { last, index: None, end: method_node(node)?.end_byte() })
}

fn shape<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, Pick)> {
    if node.kind() == "element_reference" {
        return Some((node.child_by_field_name("object")?, index_of(source, node)?));
    }
    Some((call_receiver(node)?, call_pick(source, node)?))
}

fn lazy(source: &SourceFile, node: Node<'_>) -> bool {
    is_call(node) && call_receiver(node).is_some() && call_method_name(source, node) == Some(b"lazy")
}

fn empty_block(x: Node<'_>) -> bool {
    block_of(x)
        .and_then(|b| b.child_by_field_name("body"))
        .is_none_or(|b| named_kids(b).is_empty())
}

fn passes_block(x: Node<'_>) -> bool {
    argument_nodes(x).first().is_some_and(|a| a.kind() == "block_argument")
}

/// `select` call is accepted (no offense) when it cannot be rewritten to `detect`.
fn accepted(source: &SourceFile, x: Node<'_>) -> bool {
    // RuboCop Performance/Detect does not handle numbered-parameter blocks.
    if block_of(x).is_some_and(|b| crate::cop::shared::has_numblock_param(source, b)) {
        return true;
    }
    (empty_block(x) && !passes_block(x)) || call_receiver(x).is_some_and(|r| lazy(source, r))
}

fn candidate<'a>(source: &SourceFile, x: Node<'a>) -> bool {
    let named = is_call(x) && call_method_name(source, x).is_some_and(|m| CANDIDATES.contains(&m));
    let block_ok = block_of(x).is_none() || argument_nodes(x).is_empty();
    named && block_ok
}

impl Pick {
    fn reverse(&self) -> &'static str {
        if self.last { "reverse." } else { "" }
    }
}

fn message(prefer: &str, first: &str, pick: &Pick) -> String {
    let reverse = pick.reverse();
    match pick.index {
        Some(index) => format!("Use `{reverse}{prefer}` instead of `{first}[{index}]`."),
        None => {
            let second = if pick.last { "last" } else { "first" };
            format!("Use `{reverse}{prefer}` instead of `{first}.{second}`.")
        }
    }
}

fn rewrite(source: &SourceFile, x: Node<'_>, sel: Node<'_>, pick: &Pick, prefer: &str) -> Hit {
    Hit::new(sel.start_byte(), pick.end, message(prefer, &node_text(source, sel), pick))
        .edit(x.end_byte(), pick.end, "")
        .edit(sel.start_byte(), sel.end_byte(), format!("{}{prefer}", pick.reverse()))
}

fn offense(source: &SourceFile, node: Node<'_>, prefer: &str) -> Option<Hit> {
    let (x, pick) = shape(source, node)?;
    let sel = method_node(x).filter(|_| candidate(source, x) && !accepted(source, x))?;
    Some(rewrite(source, x, sel, &pick, prefer))
}

impl Cop for Detect {
    fn name(&self) -> &'static str {
        "Performance/Detect"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"first", b"last"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config.get_str("PreferredDetect", "find")),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(Detect, "cops/performance/detect");
}
