//! Style/DirEmpty — prefer `Dir.empty?`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text,
    push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DirEmpty;

pub(super) struct Hit {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) arg: String,
    pub(super) bang: bool,
}

impl Cop for DirEmpty {
    fn name(&self) -> &'static str {
        "Style/DirEmpty"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call", "binary"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some(hit) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(hit.start);
        let rep = replacement(&hit);
        let mut diag = self.diagnostic(source, line, col, format!("Use `{rep}` instead."));
        if push_replace(&mut corrections, hit.start, hit.end, rep, self.name()) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

fn detect(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    match node.kind() {
        "call" | "command" | "command_call" => {
            hit_empty(source, node).or_else(|| hit_none(source, node))
        }
        "binary" => size_cmp::hit(source, node),
        _ => None,
    }
}

mod size_cmp;

pub(super) fn dir_call<'a>(source: &'a SourceFile, call: Node<'a>) -> Option<(String, &'a [u8])> {
    let recv = call_receiver(call)?;
    if !is_const_named(source, recv, b"Dir") {
        return None;
    }
    let m = call_method_name(source, call)?;
    if m != b"entries" && m != b"children" && m != b"each_child" {
        return None;
    }
    let arg = argument_nodes(call).first().map(|a| node_text(source, *a))?;
    Some((arg, m))
}

fn hit_empty(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"empty?") {
        return None;
    }
    let (arg, _) = dir_call(source, call_receiver(call)?)?;
    Some(Hit {
        start: call.start_byte(),
        end: call.end_byte(),
        arg,
        bang: false,
    })
}

fn hit_none(source: &SourceFile, call: Node<'_>) -> Option<Hit> {
    if call_method_name(source, call) != Some(b"none?") {
        return None;
    }
    let (arg, m) = dir_call(source, call_receiver(call)?)?;
    (m == b"each_child").then(|| Hit {
        start: call.start_byte(),
        end: call.end_byte(),
        arg,
        bang: false,
    })
}

fn replacement(hit: &Hit) -> String {
    let pref = if hit.bang { "!" } else { "" };
    format!("{pref}Dir.empty?({})", hit.arg)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DirEmpty, "cops/style/dir_empty");
}