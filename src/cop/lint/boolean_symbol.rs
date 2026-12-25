use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/BooleanSymbol — `:true` / `:false` symbols (likely typos).
pub struct BooleanSymbol;

fn boolean_name(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let bytes = node_bytes(source, node);
    match node.kind() {
        "simple_symbol" => match bytes {
            b":true" => Some("true"),
            b":false" => Some("false"),
            _ => None,
        },
        "hash_key_symbol" => match bytes {
            b"true" => Some("true"),
            b"false" => Some("false"),
            _ => None,
        },
        "delimited_symbol" => {
            let inner = string_content_text(source, node);
            match inner.as_bytes() {
                b"true" => Some("true"),
                b"false" => Some("false"),
                _ => None,
            }
        }
        _ => None,
    }
}

fn string_content_text(source: &SourceFile, node: Node<'_>) -> String {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .map(|c| node_text(source, c))
        .collect()
}

/// `{ true: x }` — colon-style pair key needs rocket conversion on fix.
fn colon_pair_key(node: Node<'_>) -> Option<Node<'_>> {
    let pair = node.parent()?;
    if pair.kind() != "pair" || pair.child_by_field_name("key") != Some(node) {
        return None;
    }
    let mut cur = pair.walk();
    pair.children(&mut cur)
        .find(|c| !c.is_named() && c.kind() == ":")
}

impl Cop for BooleanSymbol {
    fn name(&self) -> &'static str {
        "Lint/BooleanSymbol"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["simple_symbol", "hash_key_symbol", "delimited_symbol"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // `%i[true false]` / `%I[...]` arrays are exempt.
        if let Some(parent) = node.parent() {
            if parent.kind() == "symbol_array" {
                return;
            }
        }
        let Some(name) = boolean_name(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Symbol with a boolean name - you probably meant to use `{name}`."),
        );
        if let Some(corr) = corrections.as_mut() {
            fix(corr, node, name, colon_pair_key(node));
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

/// `{ true: x }` keys convert to rocket style (mirrors RuboCop's fix).
fn fix(corr: &mut Vec<Correction>, node: Node<'_>, name: &str, colon: Option<Node<'_>>) {
    corr.push(Correction {
        start: node.start_byte(),
        end: node.end_byte(),
        replacement: match colon {
            Some(_) => format!("{name} =>"),
            None => name.to_string(),
        },
        cop_name: "Lint/BooleanSymbol",
        cop_index: 0,
    });
    if let Some(colon) = colon {
        corr.push(Correction {
            start: colon.start_byte(),
            end: colon.end_byte(),
            replacement: String::new(),
            cop_name: "Lint/BooleanSymbol",
            cop_index: 0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BooleanSymbol, "cops/lint/boolean_symbol");
}
