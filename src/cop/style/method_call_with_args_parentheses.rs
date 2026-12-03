//! Style/MethodCallWithArgsParentheses — require/omit call parens.
//!
//! Implements default `EnforcedStyle: require_parentheses` only
//! (`omit_parentheses` skipped).

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

// Keep stub export live; heuristics/stubs.rs is owned by other agents.
const _: fn(&crate::parse::source::SourceFile, tree_sitter::Node<'_>, &crate::cop::CopConfig) -> bool =
    crate::cop::style::heuristics::matches_method_call_with_args_parentheses;

pub struct MethodCallWithArgsParentheses;

const MSG: &str = "Use parentheses for method calls with arguments.";

impl Cop for MethodCallWithArgsParentheses {
    fn name(&self) -> &'static str {
        "Style/MethodCallWithArgsParentheses"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_str("EnforcedStyle", "require_parentheses") != "require_parentheses" {
            return;
        }
        let Some(args) = needs_parens(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if add_parens(source, args, &mut corrections, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn needs_parens<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<Node<'a>> {
    let args = node.child_by_field_name("arguments")?;
    if args_parenthesized(args) || !has_named_arg(args) {
        return None;
    }
    let name = call_method_name(source, node)?;
    if is_operator_name(name) || allowed_method(config, name) {
        return None;
    }
    if ignored_macro(source, node, config) {
        return None;
    }
    Some(args)
}

fn has_named_arg(args: Node<'_>) -> bool {
    let mut cur = args.walk();
    args.named_children(&mut cur).next().is_some()
}

fn args_parenthesized(args: Node<'_>) -> bool {
    let mut cur = args.walk();
    args.children(&mut cur).any(|c| c.kind() == "(")
}

fn is_operator_name(name: &[u8]) -> bool {
    matches!(
        name,
        b"+" | b"-"
            | b"*"
            | b"/"
            | b"%"
            | b"**"
            | b"|"
            | b"&"
            | b"^"
            | b"<<"
            | b">>"
            | b"=="
            | b"!="
            | b"==="
            | b"<=>"
            | b"<"
            | b"<="
            | b">"
            | b">="
            | b"=~"
            | b"!~"
            | b"[]"
            | b"[]="
            | b"!"
            | b"~"
            | b"+@"
            | b"-@"
    ) || (name.ends_with(b"=") && !matches!(name, b"!=" | b"==" | b"===" | b"<=" | b">="))
}

fn allowed_method(config: &CopConfig, name: &[u8]) -> bool {
    config
        .options
        .get("AllowedMethods")
        .and_then(|v| v.as_sequence())
        .is_some_and(|seq| {
            seq.iter()
                .any(|v| v.as_str().is_some_and(|s| s.as_bytes() == name))
        })
}

fn ignored_macro(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if !config.get_bool("IgnoreMacros", true) {
        return false;
    }
    if call_receiver(node).is_some() {
        return false;
    }
    let Some(name) = call_method_name(source, node) else {
        return false;
    };
    if included_macro(config, name) {
        return false;
    }
    in_class_like_body(node)
}

fn included_macro(config: &CopConfig, name: &[u8]) -> bool {
    config
        .options
        .get("IncludedMacros")
        .and_then(|v| v.as_sequence())
        .is_some_and(|seq| {
            seq.iter()
                .any(|v| v.as_str().is_some_and(|s| s.as_bytes() == name))
        })
}

fn in_class_like_body(node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        match p.kind() {
            "body_statement" => {
                return p
                    .parent()
                    .is_some_and(|g| matches!(g.kind(), "class" | "module" | "singleton_class"));
            }
            "method" | "singleton_method" | "block" | "do_block" => return false,
            _ => cur = p.parent(),
        }
    }
    false
}

fn add_parens(
    source: &SourceFile,
    args: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    cop: &'static str,
) -> bool {
    let Some(corr) = corrections.as_deref_mut() else {
        return false;
    };
    let text = node_bytes(source, args);
    let replacement = format!("({})", String::from_utf8_lossy(text));
    corr.push(Correction {
        start: args.start_byte(),
        end: args.end_byte(),
        replacement,
        cop_name: cop,
        cop_index: 0,
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        MethodCallWithArgsParentheses,
        "cops/style/method_call_with_args_parentheses"
    );
}
