//! RSpec/SharedExamples — string vs symbol names for shared examples.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, string_lit_text};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SharedExamples;
const INCLUDE: &[&[u8]] = &[b"it_behaves_like", b"it_should_behave_like", b"include_examples", b"include_context"];
const DEFINE: &[&[u8]] = &[b"shared_examples", b"shared_examples_for"];

fn shared_name_arg<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    let method = bare_rspec_call(source, node).or_else(|| {
        call_receiver(node).is_none().then(|| call_method_name(source, node)).flatten()
    })?;
    if !INCLUDE.contains(&method) && !DEFINE.contains(&method) { return None; }
    let arg = argument_nodes(node).into_iter().next()?;
    Some((arg, node_bytes(source, arg)))
}

fn offense_is_string(arg: Node<'_>, style: &str) -> bool {
    let sym = matches!(arg.kind(), "simple_symbol" | "symbol");
    let str_ = matches!(arg.kind(), "string" | "raw_string");
    (style == "symbol" && str_) || (style == "string" && sym)
}

fn preferred(source: &SourceFile, arg: Node<'_>, style: &str) -> String {
    if style == "symbol" {
        let text = string_lit_text(source, arg).unwrap_or("");
        format!(":{}", text.replace(' ', "_"))
    } else {
        let b = node_bytes(source, arg).strip_prefix(b":").unwrap_or(node_bytes(source, arg));
        let text = std::str::from_utf8(b).unwrap_or("");
        format!("'{}'", text.replace('_', " "))
    }
}

impl Cop for SharedExamples {
    fn name(&self) -> &'static str { "RSpec/SharedExamples" }
    fn supports_autocorrect(&self) -> bool { true }
    fn default_include(&self) -> &'static [&'static str] { RSPEC_INCLUDE }
    fn interested_node_kinds(&self) -> &'static [&'static str] { &["call", "command"] }

    fn check_node(
        &self, source: &SourceFile, node: Node<'_>, config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "string");
        let Some((arg, _)) = shared_name_arg(source, node) else { return; };
        if !offense_is_string(arg, style) { return; }
        let pref = preferred(source, arg, style);
        let (line, col) = source.offset_to_line_col(arg.start_byte());
        let bad = std::str::from_utf8(node_bytes(source, arg)).unwrap_or("");
        let mut diag = self.diagnostic(
            source, line, col,
            format!("Prefer {pref} over `{bad}` to titleize shared examples."),
        );
        if push_replace(&mut corrections, arg.start_byte(), arg.end_byte(), &pref, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SharedExamples, "cops/rspec/shared_examples");
}
