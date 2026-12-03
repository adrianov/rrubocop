//! RSpec/VerifiedDoubles — prefer verifying doubles.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VerifiedDoubles;

const MSG: &str = "Prefer using verifying doubles over normal doubles.";

fn is_string_name(arg: Node<'_>) -> bool {
    matches!(arg.kind(), "string" | "raw_string")
}

impl Cop for VerifiedDoubles {
    fn name(&self) -> &'static str {
        "RSpec/VerifiedDoubles"
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"double", b"spy"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        if method != b"double" && method != b"spy" {
            return;
        }
        if call_receiver(node).is_some() {
            return;
        }
        let args = argument_nodes(node);
        let ignore_unnamed = config.get_bool("IgnoreUnnamedDoubles", true);
        if args.is_empty() {
            if ignore_unnamed {
                return;
            }
        } else if !is_string_name(args[0]) {
            // symbol name — allowed by fixture no_offense
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        let (line, col) = source.offset_to_line_col(meth.start_byte());
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VerifiedDoubles, "cops/rspec/verified_doubles");
}
