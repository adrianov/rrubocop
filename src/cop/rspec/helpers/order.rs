//! Example-boundary helpers for ordering cops.

use tree_sitter::Node;

use crate::cop::shared::call_method_name;

use super::{bare_rspec_call, call_block, is_example, is_group};

/// All RSpec Includes (non-empty group content).
const INCLUDES: &[&[u8]] = &[
    b"include_examples",
    b"include_context",
    b"it_behaves_like",
    b"it_should_behave_like",
];

/// RuboCop `Includes.examples` — used as LetBeforeExamples boundaries (not `include_context`).
const EXAMPLE_INCLUDES: &[&[u8]] = &[
    b"include_examples",
    b"it_behaves_like",
    b"it_should_behave_like",
];

pub fn include_example_call(method: &[u8]) -> bool {
    INCLUDES.contains(&method)
}

pub fn example_boundary(source: &crate::parse::source::SourceFile, stmt: Node<'_>) -> bool {
    if !matches!(stmt.kind(), "call" | "command") {
        return false;
    }
    if bare_rspec_call(source, stmt).is_some_and(|n| is_example(n) || is_group(n)) {
        return call_block(stmt).is_some();
    }
    call_method_name(source, stmt).is_some_and(|m| EXAMPLE_INCLUDES.contains(&m))
}

pub fn first_example_index(
    source: &crate::parse::source::SourceFile,
    stmts: &[Node<'_>],
) -> Option<usize> {
    stmts.iter().position(|s| example_boundary(source, *s))
}
