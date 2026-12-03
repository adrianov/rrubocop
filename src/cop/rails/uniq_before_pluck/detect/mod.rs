//! Rails/UniqBeforePluck — prefer `distinct.pluck` over `pluck.uniq`.

mod match_call;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use match_call::pluck_uniq;
use replace::distinct_edits;

pub struct UniqBeforePluck;

const MSG: &str = "Use `distinct` before `pluck`.";

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let conservative = config.get_str("EnforcedStyle", "conservative") != "aggressive";
    let (pluck, uniq_meth) = pluck_uniq(source, node, conservative)?;
    let (remove, insert) = distinct_edits(source, pluck, uniq_meth);
    Some(
        Hit::new(uniq_meth.start_byte(), uniq_meth.end_byte(), MSG.to_string())
            .edit(remove.0, remove.1, remove.2)
            .edit(insert.0, insert.1, insert.2),
    )
}

impl Cop for UniqBeforePluck {
    fn name(&self) -> &'static str {
        "Rails/UniqBeforePluck"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"uniq"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UniqBeforePluck, "cops/rails/uniq_before_pluck");
}
