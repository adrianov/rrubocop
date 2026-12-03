//! Style/RedundantRegexpConstructor — `Regexp.new(/re/)` → `/re/`.

mod detect;

use tree_sitter::Node;

use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
use detect::offense;

pub struct RedundantRegexpConstructor;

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
        let Some((off_start, msg, rep)) = offense(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(off_start);
        let mut diag = self.diagnostic(source, line, col, msg);
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            rep,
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
