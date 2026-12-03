//! Style/ConcatArrayLiterals — `concat([a])` → `push(a)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ConcatArrayLiterals;

impl Cop for ConcatArrayLiterals {
    fn name(&self) -> &'static str {
        "Style/ConcatArrayLiterals"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"concat"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(sug) = push_suggestion(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(sug.start);
        let mut diag = self.diagnostic(source, line, col, sug.message);
        if let Some(prefer) = sug.replacement {
            if push_replace(&mut corrections, sug.start, node.end_byte(), prefer, self.name()) {
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

struct PushSug {
    start: usize,
    message: String,
    replacement: Option<String>,
}

fn push_suggestion(source: &SourceFile, node: Node<'_>) -> Option<PushSug> {
    let args = concat_array_args(node)?;
    let start = method_start(node);
    let current = call_tail(source, node);
    if args.iter().any(|a| bad_percent(*a)) {
        return Some(percent_push_sug(start, &current));
    }
    Some(good_push_sug(source, start, &current, &args))
}

fn concat_array_args(node: Node<'_>) -> Option<Vec<Node<'_>>> {
    let args = argument_nodes(node);
    if args.is_empty() || !args.iter().all(|a| a.kind() == "array") {
        return None;
    }
    Some(args)
}

fn percent_push_sug(start: usize, current: &str) -> PushSug {
    PushSug {
        start,
        message: format!(
            "Use `push` with elements as arguments without array brackets instead of `{current}`."
        ),
        replacement: None,
    }
}

fn good_push_sug(source: &SourceFile, start: usize, current: &str, args: &[Node<'_>]) -> PushSug {
    let prefer = format!(
        "push({})",
        args.iter()
            .flat_map(|a| elems(source, *a))
            .collect::<Vec<_>>()
            .join(", ")
    );
    PushSug {
        start,
        message: format!("Use `{prefer}` instead of `{current}`."),
        replacement: Some(prefer),
    }
}

fn method_start(node: Node<'_>) -> usize {
    node.child_by_field_name("method")
        .or_else(|| node.child_by_field_name("name"))
        .map(|n| n.start_byte())
        .unwrap_or_else(|| node.start_byte())
}

fn call_tail(source: &SourceFile, node: Node<'_>) -> String {
    let full = node_text(source, node);
    full.split_once('.')
        .map(|(_, r)| r.trim().to_string())
        .unwrap_or(full)
}

fn elems(source: &SourceFile, array: Node<'_>) -> Vec<String> {
    let mut cur = array.walk();
    array
        .named_children(&mut cur)
        .filter(|c| c.kind() != "comment")
        .map(|c| node_text(source, c))
        .collect()
}

fn bad_percent(array: Node<'_>) -> bool {
    let mut cur = array.walk();
    array.named_children(&mut cur).any(|ch| {
        ch.kind() == "percent_literal"
            && ch.named_children(&mut ch.walk()).any(|k| !matches!(k.kind(), "string" | "symbol"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ConcatArrayLiterals, "cops/style/concat_array_literals");
}