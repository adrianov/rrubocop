//! RSpec/AnyInstance — avoid global instance stubs.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct AnyInstance;

const NAMES: &[&[u8]] = &[b"any_instance", b"allow_any_instance_of", b"expect_any_instance_of"];

impl Cop for AnyInstance {
    fn name(&self) -> &'static str {
        "RSpec/AnyInstance"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if !NAMES.contains(&method) || call_receiver(node).is_some() {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        let name = std::str::from_utf8(method).unwrap_or("any_instance");
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Avoid stubbing using `{name}`."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(AnyInstance, "cops/rspec/any_instance");
}
