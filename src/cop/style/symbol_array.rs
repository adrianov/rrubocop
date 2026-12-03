//! Style/SymbolArray — `%i`/`%I` vs bracketed symbol arrays.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SymbolArray;

const PERCENT_MSG: &str = "Use `%i` or `%I` for an array of symbols.";
const ARRAY_MSG: &str = "Use {} for an array of symbols.";
const DELIMS: &[char] = &['[', ']', '(', ')'];

impl Cop for SymbolArray {
    fn name(&self) -> &'static str {
        "Style/SymbolArray"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["array", "symbol_array"]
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
            "symbol_array" => {
                check_percent(self, source, node, style, diagnostics, &mut corrections)
            }
            _ => {}
        }
    }
}

fn check_brackets(
    cop: &SymbolArray,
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
    if elems.len() < min_size || !elems.iter().all(|e| is_plain_sym(*e)) {
        return;
    }
    if complex_content(source, &elems) {
        return;
    }
    report(
        cop,
        source,
        node,
        PERCENT_MSG,
        Some(to_percent_i(source, &elems)),
        diagnostics,
        corrections,
    );
}

fn check_percent(
    cop: &SymbolArray,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let elems = array_elems(node);
    if style != "brackets" && !complex_content(source, &elems) {
        return;
    }
    let bracketed = to_bracketed_syms(source, &elems);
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
    cop: &SymbolArray,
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

fn is_plain_sym(node: Node<'_>) -> bool {
    matches!(node.kind(), "simple_symbol" | "delimited_symbol")
}

fn complex_content(source: &SourceFile, elems: &[Node<'_>]) -> bool {
    elems.iter().any(|sym| sym_is_complex(source, *sym))
}

fn sym_is_complex(source: &SourceFile, sym: Node<'_>) -> bool {
    let content = String::from_utf8_lossy(node_bytes(source, sym))
        .trim_start_matches(':')
        .replace(['\'', '"'], "");
    if DELIMS.iter().any(|d| content == d.to_string()) {
        return false;
    }
    let stripped = strip_delim_pairs(&content);
    content.contains(' ') || DELIMS.iter().any(|d| stripped.contains(*d))
}

fn strip_delim_pairs(content: &str) -> String {
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| regex::Regex::new(r"(\[[^\s\[\]]*\]|\([^\s()]*\))").expect("re"));
    let mut out = content.to_string();
    loop {
        let next = re.replace_all(&out, "").into_owned();
        if next == out {
            return out;
        }
        out = next;
    }
}

fn to_percent_i(source: &SourceFile, elems: &[Node<'_>]) -> String {
    let words: Vec<String> = elems
        .iter()
        .map(|e| {
            String::from_utf8_lossy(node_bytes(source, *e))
                .trim_start_matches(':')
                .replace(['\'', '"'], "")
        })
        .collect();
    format!("%i[{}]", words.join(" "))
}

fn to_bracketed_syms(source: &SourceFile, elems: &[Node<'_>]) -> String {
    if elems.is_empty() {
        return "[]".to_string();
    }
    let parts: Vec<String> = elems
        .iter()
        .map(|e| {
            let raw = String::from_utf8_lossy(node_bytes(source, *e)).replace('\\', "");
            if raw.starts_with(':') {
                raw
            } else {
                format!(":{raw}")
            }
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
    crate::cop_fixture_tests!(SymbolArray, "cops/style/symbol_array");
}
