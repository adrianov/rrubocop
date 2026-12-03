//! Style/RedundantRegexpConstructor — `Regexp.new(/re/)` → `/re/`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, is_const_named, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantRegexpConstructor;

fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'static str, Node<'a>)> {
    let method = call_method_name(source, node)?;
    let meth = match method {
        b"new" => "new",
        b"compile" => "compile",
        _ => return None,
    };
    let recv = call_receiver(node)?;
    if !is_const_named(source, recv, b"Regexp") {
        return None;
    }
    let arg = *argument_nodes(node).first()?;
    if arg.kind() != "regex" {
        return None;
    }
    Some((meth, arg))
}

impl Cop for RedundantRegexpConstructor {
    fn name(&self) -> &'static str {
        "Style/RedundantRegexpConstructor"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"new", b"compile"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((method, regex)) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(
            source,
            line,
            col,
            format!("Remove the redundant `Regexp.{method}`."),
        );
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            node_text(source, regex),
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantRegexpConstructor,
        "cops/style/redundant_regexp_constructor"
    );
}
