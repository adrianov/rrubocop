//! RSpec/BeforeAfterAll — avoid `before(:all)` / `after(:context)`.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, bare_rspec_call, first_sym_arg};
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BeforeAfterAll;

fn hook_scope<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(&'a [u8], &'a [u8])> {
    let name = bare_rspec_call(source, node).or_else(|| call_method_name(source, node))?;
    if name != b"before" && name != b"after" {
        return None;
    }
    let scope = first_sym_arg(source, node)?;
    if scope != b"all" && scope != b"context" {
        return None;
    }
    Some((name, scope))
}

impl Cop for BeforeAfterAll {
    fn name(&self) -> &'static str {
        "RSpec/BeforeAfterAll"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"before", b"after"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some((name, scope)) = hook_scope(source, node) else {
            return;
        };
        let hook = format!(
            "{}(:{})",
            std::str::from_utf8(name).unwrap_or("before"),
            std::str::from_utf8(scope).unwrap_or("all")
        );
        let (line, col) = source.offset_to_line_col(node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Beware of using `{hook}` as it may cause state to leak between tests."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BeforeAfterAll, "cops/rspec/before_after_all");
}
