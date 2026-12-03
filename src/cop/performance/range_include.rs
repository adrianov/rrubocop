//! Performance/RangeInclude — `Range#cover?` instead of `include?` / `member?`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, method_node, named_kids};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, emit_opt};

pub struct RangeInclude;

/// `1..2` or `(1..2)`.
fn range_literal(node: Node<'_>) -> bool {
    match node.kind() {
        "range" => true,
        "parenthesized_statements" => matches!(named_kids(node).as_slice(), [r] if r.kind() == "range"),
        _ => false,
    }
}

fn message(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let method = String::from_utf8_lossy(call_method_name(source, node)?);
    Some(format!("Use `Range#cover?` instead of `Range#{method}`."))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    call_receiver(node).filter(|r| range_literal(*r))?;
    let (start, end) = (method_node(node)?.start_byte(), method_node(node)?.end_byte());
    Some(Hit::new(start, end, message(source, node)?).edit(start, end, "cover?"))
}

impl Cop for RangeInclude {
    fn name(&self) -> &'static str {
        "Performance/RangeInclude"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"include?", b"member?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RangeInclude, "cops/performance/range_include");
}
