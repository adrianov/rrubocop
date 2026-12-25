//! Style/StderrPuts — `warn` instead of `$stderr.puts` / `STDERR.puts`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StderrPuts;

/// `nil`/cbase-rooted constant read: `STDERR` or `::STDERR` (not `Foo::STDERR`).
fn const_named_cbase(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    match node.kind() {
        "constant" => node_bytes(source, node) == name,
        "scope_resolution" => {
            let mut full = Vec::with_capacity(name.len() + 2);
            full.extend_from_slice(b"::");
            full.extend_from_slice(name);
            node_bytes(source, node) == full.as_slice()
        }
        _ => false,
    }
}

fn stderr_receiver(source: &SourceFile, receiver: Node<'_>) -> Option<String> {
    let text = node_bytes(source, receiver);
    if receiver.kind() == "global_variable" && text == b"$stderr" {
        return Some("$stderr".into());
    }
    if const_named_cbase(source, receiver, b"STDERR") {
        return Some(String::from_utf8_lossy(text).into_owned());
    }
    None
}

fn argument_count(node: Node<'_>) -> usize {
    node.child_by_field_name("arguments").map_or(0, |a| {
        let mut cur = a.walk();
        a.named_children(&mut cur).count()
    })
}

/// `$stderr.puts …` with at least one argument (reference matcher requires one).
fn offense(source: &SourceFile, node: Node<'_>) -> Option<(usize, String)> {
    if call_method_name(source, node)? != b"puts" {
        return None;
    }
    let receiver = call_receiver(node)?;
    let receiver_src = stderr_receiver(source, receiver)?;
    if argument_count(node) == 0 {
        return None;
    }
    let selector = node.child_by_field_name("method")?;
    Some((selector.end_byte(), format!("{}.puts", receiver_src)))
}

impl Cop for StderrPuts {
    fn name(&self) -> &'static str {
        "Style/StderrPuts"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"puts"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // Reference registers on `send` only (`&.` forms are csend, not matched).
        if crate::cop::shared::call_safe_navigation(node) {
            return;
        }
        let Some((selector_end, bad)) = offense(source, node) else {
            return;
        };
        let msg = format!("Use `warn` instead of `{bad}` to allow such output to be disabled.");
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = selector_end - node.start_byte();
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start: node.start_byte(),
                end: selector_end,
                replacement: "warn".into(),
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
    crate::cop_fixture_tests!(StderrPuts, "cops/style/stderr_puts");
}
