//! RSpecRails/HttpStatusNameConsistency — prefer current Rack status names.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HttpStatusNameConsistency;

fn report(
    cop: &HttpStatusNameConsistency,
    source: &SourceFile,
    arg: Node<'_>,
    name: &[u8],
    prefer: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let current = std::str::from_utf8(name).unwrap_or("");
    let (line, col) = source.offset_to_line_col(arg.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use `Prefer `:{prefer}` over `:{current}`."),
    );
    if push_replace(
        corrections,
        arg.start_byte(),
        arg.end_byte(),
        format!(":{prefer}"),
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn preferred(name: &[u8]) -> Option<&'static str> {
    match name {
        b"unprocessable_entity" => Some("unprocessable_content"),
        b"payload_too_large" => Some("content_too_large"),
        _ => None,
    }
}

fn status_sym<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, &'a [u8])> {
    if call_receiver(node).is_some() || call_method_name(source, node) != Some(b"have_http_status") {
        return None;
    }
    let arg = argument_nodes(node).into_iter().next()?;
    if !matches!(arg.kind(), "simple_symbol" | "symbol") {
        return None;
    }
    let raw = node_bytes(source, arg);
    Some((arg, raw.strip_prefix(b":").unwrap_or(raw)))
}

impl Cop for HttpStatusNameConsistency {
    fn name(&self) -> &'static str {
        "RSpecRails/HttpStatusNameConsistency"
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

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"have_http_status"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("__RackVersion", 3.1) < 3.1 {
            return;
        }
        let Some((arg, name)) = status_sym(source, node) else {
            return;
        };
        let Some(prefer) = preferred(name) else {
            return;
        };
        report(self, source, arg, name, prefer, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        HttpStatusNameConsistency,
        "cops/rspec_rails/http_status_name_consistency"
    );

    #[test]
    fn skips_old_rack() {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("__RackVersion".into(), serde_yml::Value::from(3.0));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HttpStatusNameConsistency,
            b"it { is_expected.to have_http_status :unprocessable_entity }\n",
            cfg,
        );
    }
}
