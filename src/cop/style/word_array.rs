//! Style/WordArray — `%w`/`%W` vs bracketed string arrays.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct WordArray;

const PERCENT_MSG: &str = "Use `%w` or `%W` for an array of words.";
const ARRAY_MSG: &str = "Use {} for an array of words.";

impl Cop for WordArray {
    fn name(&self) -> &'static str {
        "Style/WordArray"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["array", "string_array"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "percent");
        match node.kind() {
            "array" => check_brackets(
                self,
                source,
                node,
                style,
                config.get_usize("MinSize", 2),
                diagnostics,
                &mut corrections,
            ),
            "string_array" => check_percent(self, source, node, style, diagnostics, &mut corrections),
            _ => {}
        }
    }
}

fn check_brackets(
    cop: &WordArray,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    min_size: usize,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if style != "percent" {
        return;
    }
    let elems = array_elems(node);
    if elems.len() < min_size || !elems.iter().all(|e| plain_word_string(source, *e)) {
        return;
    }
    if within_complex_matrix(source, node) {
        return;
    }
    report(
        cop,
        source,
        node,
        PERCENT_MSG,
        Some(to_percent_w(source, &elems)),
        diagnostics,
        corrections,
    );
}

fn check_percent(
    cop: &WordArray,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if style != "brackets" && !percent_has_space(source, node) {
        return;
    }
    let bracketed = to_bracketed_words(source, node);
    report(
        cop,
        source,
        node,
        &ARRAY_MSG.replacen("{}", &prefer_label(&bracketed), 1),
        Some(bracketed),
        diagnostics,
        corrections,
    );
}

fn report(
    cop: &WordArray,
    source: &SourceFile,
    node: Node<'_>,
    msg: &str,
    replacement: Option<String>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    if let Some(repl) = replacement {
        if push_replace(corrections, node.start_byte(), node.end_byte(), repl, cop.name()) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

fn array_elems(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.named_children(&mut cur).collect()
}

fn plain_word_string(source: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() != "string" || has_interpolation(node) || node_bytes(source, node).starts_with(b"<<")
    {
        return false;
    }
    string_content_text(source, node).is_some_and(|c| is_word(c) && !c.contains(' '))
}

fn has_interpolation(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|c| c.kind() == "interpolation")
}

fn string_content_text<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a str> {
    let mut cur = node.walk();
    let parts: Vec<_> = node
        .named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .collect();
    (parts.len() == 1)
        .then(|| std::str::from_utf8(node_bytes(source, parts[0])).ok())
        .flatten()
}

fn is_word(s: &str) -> bool {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| regex::Regex::new(r"(?u)\A(?:\w|\w-\w|\n|\t)+\z").expect("word regex"))
        .is_match(s)
}

fn within_complex_matrix(source: &SourceFile, node: Node<'_>) -> bool {
    let Some(parent) = node.parent().filter(|p| p.kind() == "array") else {
        return false;
    };
    let kids = array_elems(parent);
    kids.iter().all(|k| k.kind() == "array") && kids.iter().any(|sub| sub_has_complex(source, *sub))
}

fn sub_has_complex(source: &SourceFile, sub: Node<'_>) -> bool {
    array_elems(sub)
        .iter()
        .any(|e| !plain_word_string(source, *e))
}

fn percent_has_space(source: &SourceFile, node: Node<'_>) -> bool {
    array_elems(node).iter().any(|e| {
        std::str::from_utf8(node_bytes(source, *e))
            .map(|s| s.contains(' '))
            .unwrap_or(false)
    })
}

fn to_percent_w(source: &SourceFile, elems: &[Node<'_>]) -> String {
    let words: Vec<&str> = elems
        .iter()
        .filter_map(|e| string_content_text(source, *e))
        .collect();
    format!("%w[{}]", words.join(" "))
}

fn to_bracketed_words(source: &SourceFile, node: Node<'_>) -> String {
    let elems = array_elems(node);
    if elems.is_empty() {
        return "[]".to_string();
    }
    let parts: Vec<String> = elems
        .iter()
        .map(|e| {
            let s = String::from_utf8_lossy(node_bytes(source, *e)).replace('\\', "");
            format!("'{}'", s.replace('\'', "\\'"))
        })
        .collect();
    format!("[{}]", parts.join(", "))
}

fn prefer_label(bracketed: &str) -> String {
    if bracketed.contains('\n') {
        "an array literal `[...]`".to_string()
    } else {
        format!("`{bracketed}`")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(WordArray, "cops/style/word_array");
}
