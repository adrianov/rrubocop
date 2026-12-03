//! RSpec/SharedExamples — string vs symbol names for shared examples.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{
    RSPEC_INCLUDE, bare_rspec_call, include_example_call, string_lit_text,
};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct SharedExamples;

const DEFINE: &[&[u8]] = &[b"shared_examples", b"shared_examples_for"];

fn shared_method<'a>(source: &'a SourceFile, node: Node<'_>) -> Option<&'a [u8]> {
    bare_rspec_call(source, node).or_else(|| {
        call_receiver(node)
            .is_none()
            .then(|| call_method_name(source, node))
            .flatten()
    })
}

fn is_shared_call(method: &[u8]) -> bool {
    include_example_call(method) || DEFINE.contains(&method)
}

fn shared_name_arg<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let method = shared_method(source, node)?;
    if !is_shared_call(method) {
        return None;
    }
    argument_nodes(node).into_iter().next()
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
        let text = std::str::from_utf8(
            node_bytes(source, arg)
                .strip_prefix(b":")
                .unwrap_or(node_bytes(source, arg)),
        )
        .unwrap_or("");
        format!("'{}'", text.replace('_', " "))
    }
}

fn report(
    cop: &SharedExamples,
    source: &SourceFile,
    arg: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let pref = preferred(source, arg, style);
    let (line, col) = source.offset_to_line_col(arg.start_byte());
    let bad = std::str::from_utf8(node_bytes(source, arg)).unwrap_or("");
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Prefer {pref} over `{bad}` to titleize shared examples."),
    );
    if push_replace(
        corrections,
        arg.start_byte(),
        arg.end_byte(),
        &pref,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

impl Cop for SharedExamples {
    fn name(&self) -> &'static str {
        "RSpec/SharedExamples"
    }
    fn supports_autocorrect(&self) -> bool {
        true
    }
    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "string");
        let Some(arg) = shared_name_arg(source, node) else {
            return;
        };
        if !offense_is_string(arg, style) {
            return;
        }
        report(self, source, arg, style, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SharedExamples, "cops/rspec/shared_examples");
}
