//! Lint/SendWithMixinArgument — `Foo.send(:include, Bar)` → `Foo.include Bar`.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/send_with_mixin_argument.rb

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/SendWithMixinArgument.
pub struct SendWithMixinArgument;

const MIXIN_METHODS: [&str; 3] = ["include", "prepend", "extend"];

fn chars(bytes: Vec<u8>) -> String {
    bytes.into_iter().map(|b| b as char).collect()
}

fn module_value(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(chars(node_bytes(source, node)[1..].to_vec())),
        "string" => string_content(source, node).map(chars),
        _ => None,
    }
}

fn string_content(source: &SourceFile, node: Node<'_>) -> Option<Vec<u8>> {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .filter(|c| c.kind() == "string_content")
        .map(|c| node_bytes(source, c).to_vec())
        .reduce(|mut a, mut b| {
            a.append(&mut b);
            a
        })
}

fn is_const_kind(node: Node<'_>) -> bool {
    matches!(node.kind(), "constant" | "scope_resolution")
}

fn method_and_modules<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(String, String, usize, usize)> {
    let args = argument_nodes(node);
    let method = mixin_method(source, node, args.first().copied())?;
    Some((
        method,
        joined_module_list(source, &args)?,
        method_name_span(node),
        node.end_byte(),
    ))
}

/// Receiver must be a constant; first arg names a recognized mixin method.
fn mixin_method(
    source: &SourceFile,
    node: Node<'_>,
    first: Option<Node<'_>>,
) -> Option<String> {
    let recv = node.child_by_field_name("receiver")?;
    if !is_const_kind(recv) {
        return None;
    }
    let method = module_value(source, first?)?;
    MIXIN_METHODS.contains(&method.as_str()).then_some(method)
}

/// Byte offset where the `.send` method name starts.
fn method_name_span(node: Node<'_>) -> usize {
    node.child_by_field_name("method")
        .map_or_else(|| node.end_byte(), |m| m.start_byte())
}

/// Mixin args after the method name — every one a constant node.
fn const_modules<'a>(args: &[Node<'a>]) -> Option<Vec<Node<'a>>> {
    let modules: Vec<Node<'_>> = args.iter().skip(1).copied().collect();
    (!modules.is_empty() && modules.iter().all(|m| is_const_kind(*m))).then_some(modules)
}

/// Comma-joined module names; `None` when there are no const mixin modules.
fn joined_module_list(source: &SourceFile, args: &[Node<'_>]) -> Option<String> {
    let modules = const_modules(args)?;
    let joined = modules
        .iter()
        .map(|m| node_bytes(source, *m).to_vec())
        .collect::<Vec<_>>()
        .join(&b", "[..]);
    Some(String::from_utf8_lossy(&joined).into_owned())
}

impl Cop for SendWithMixinArgument {
    fn name(&self) -> &'static str {
        "Lint/SendWithMixinArgument"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"send", b"public_send", b"__send__"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, modules, start, end)) = method_and_modules(source, node) else {
            return;
        };
        let bad = String::from_utf8_lossy(&source.as_bytes()[start..end]).into_owned();
        let message = format!("Use `{method} {modules}` instead of `{bad}`.");
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, message);
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start,
                end,
                replacement: format!("{method} {modules}"),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SendWithMixinArgument, "cops/lint/send_with_mixin_argument");
}
