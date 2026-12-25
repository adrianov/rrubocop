//! Style/KeywordParametersOrder — optional keyword parameters go last.

use tree_sitter::Node;

use crate::cop::shared::{collect_comments, node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct KeywordParametersOrder;

const MSG: &str = "Place optional keyword parameters at the end of the parameters list.";

fn has_value(param: Node<'_>) -> bool {
    param.child_by_field_name("value").is_some()
}

/// Keyword params with no default following `node` among its siblings.
fn offense_params<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let siblings = siblings_after(node)?;
    Some(
        siblings
            .into_iter()
            .filter(|s| s.kind() == "keyword_parameter" && !has_value(*s))
            .collect(),
    )
}

/// Children after `node` in its parent's child list.
fn siblings_after<'a>(node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let parent = node.parent()?;
    let mut cur = parent.walk();
    let siblings: Vec<_> = parent.children(&mut cur).collect();
    let idx = siblings.iter().position(|s| s.id() == node.id())?;
    Some(siblings[idx + 1..].iter().copied().collect())
}

fn is_first_kwoptarg(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let mut cur = parent.walk();
    parent
        .children(&mut cur)
        .find(|s| s.kind() == "keyword_parameter" && has_value(*s))
        .is_some_and(|first| first.id() == node.id())
}

fn params_have_comments(node: Node<'_>, _source: &SourceFile) -> bool {
    let Some(params) = node.parent() else {
        return false;
    };
    let mut root = node;
    while let Some(parent) = root.parent() {
        root = parent;
    }
    let range = params.start_byte()..params.end_byte();
    collect_comments(root).iter().any(|c| range.contains(&c.start_byte()))
}

/// Remove `kwarg, ` (or `, kwarg`) including the separating comma.
fn removal_range(source: &SourceFile, kwarg: Node<'_>) -> (usize, usize) {
    let mut start = kwarg.start_byte();
    while start > 0 && source.as_bytes()[start - 1].is_ascii_whitespace() {
        start -= 1;
    }
    if start > 0 && source.as_bytes()[start - 1] == b',' {
        start -= 1;
    }
    (start, kwarg.end_byte())
}

fn correction(
    source: &SourceFile,
    node: Node<'_>,
    kwargs: &[Node<'_>],
) -> Vec<(usize, usize, String)> {
    if params_have_comments(node, source) || !is_first_kwoptarg(node) {
        return Vec::new();
    }
    let mut edits = Vec::new();
    edits.push((node.start_byte(), node.start_byte(), format!("{}, ", moved_list(source, kwargs))));
    for kwarg in kwargs {
        edits.push((removal_range(source, *kwarg).0, kwarg.end_byte(), String::new()));
    }
    edits
}

/// `k1, k2` source of the moved kwargs.
fn moved_list(source: &SourceFile, kwargs: &[Node<'_>]) -> String {
    kwargs
        .iter()
        .map(|k| node_text(source, *k))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Cop for KeywordParametersOrder {
    fn name(&self) -> &'static str {
        "Style/KeywordParametersOrder"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["keyword_parameter"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if !has_value(node) {
            return;
        }
        let Some(kwargs) = offense_params(node) else {
            return;
        };
        if kwargs.is_empty() {
            return;
        }
        report(self, source, node, kwargs, corrections, diagnostics);
    }
}

/// Diagnostic + move-to-end edits for the flagged keyword parameter.
fn report(
    cop: &KeywordParametersOrder,
    source: &SourceFile,
    node: Node<'_>,
    kwargs: Vec<Node<'_>>,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node_bytes(source, node).len();
    let edits = correction(source, node, &kwargs);
    diag.correctable = !edits.is_empty();
    for (s, e, t) in edits {
        push_replace(&mut corrections, s, e, t, cop.name());
    }
    diag.corrected = diag.correctable;
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(KeywordParametersOrder, "cops/style/keyword_parameters_order");
}
