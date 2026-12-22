//! FactoryBot/FactoryNameStyle — factory names as symbols or strings.

use tree_sitter::Node;

use super::support::{SPEC_INCLUDE, factory_call};
use crate::cop::shared::{argument_nodes, node_bytes, node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FactoryNameStyle;

fn plain_string(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    if node
        .named_children(&mut cur)
        .any(|c| c.kind() == "interpolation")
    {
        return None;
    }
    let raw = node_text(source, node);
    raw.strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
        .map(str::to_string)
}

fn preferred_name(source: &SourceFile, name: Node<'_>, style: &str) -> Option<String> {
    if style == "string" {
        symbol_name(source, name).map(|s| format!("\"{s}\""))
    } else {
        plain_string(source, name)
            .filter(|s| !s.contains('/'))
            .map(|s| format!(":{s}"))
    }
}

fn symbol_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if !matches!(node.kind(), "simple_symbol" | "symbol") {
        return None;
    }
    let raw = node_bytes(source, node);
    Some(
        std::str::from_utf8(raw.strip_prefix(b":").unwrap_or(raw))
            .ok()?
            .to_string(),
    )
}

impl Cop for FactoryNameStyle {
    fn name(&self) -> &'static str {
        "FactoryBot/FactoryNameStyle"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        SPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        super::support::METHODS
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !factory_call(source, node) {
            return;
        }
        if config.get_bool("ExplicitOnly", false)
            && crate::cop::shared::call_receiver(node).is_none()
        {
            return;
        }
        let Some(name) = argument_nodes(node).into_iter().next() else {
            return;
        };
        let style = config.get_str("EnforcedStyle", "symbol");
        let Some(prefer) = preferred_name(source, name, style) else {
            return;
        };
        report(self, source, name, style, prefer, diagnostics, &mut corrections);
    }
}

fn report(
    cop: &FactoryNameStyle,
    source: &SourceFile,
    name: Node<'_>,
    style: &str,
    prefer: String,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(name.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        format!("Use {style} to refer to a factory."),
    );
    if push_replace(
        corrections,
        name.start_byte(),
        name.end_byte(),
        prefer,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FactoryNameStyle, "cops/factory_bot/factory_name_style");
}
