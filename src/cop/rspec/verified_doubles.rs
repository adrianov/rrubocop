//! RSpec/VerifiedDoubles — prefer verifying doubles.

use tree_sitter::Node;

use crate::cop::rspec::helpers::{RSPEC_INCLUDE, method_loc};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct VerifiedDoubles;

const MSG: &str = "Prefer using verifying doubles over normal doubles.";

fn is_string_name(arg: Node<'_>) -> bool {
    matches!(arg.kind(), "string" | "raw_string")
}

fn unverified_double(method: &[u8], args: &[Node<'_>], ignore_unnamed: bool) -> bool {
    if method != b"double" && method != b"spy" {
        return false;
    }
    if args.is_empty() {
        return !ignore_unnamed;
    }
    is_string_name(args[0])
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
        if call_receiver(node).is_some() {
            return;
        }
        if !unverified_double(
            method,
            &argument_nodes(node),
            config.get_bool("IgnoreUnnamedDoubles", true),
        ) {
            return;
        }
        let (line, col) = method_loc(source, node);
        diagnostics.push(self.diagnostic(source, line, col, MSG.into()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(VerifiedDoubles, "cops/rspec/verified_doubles");
}