#![allow(dead_code)]
//! Heuristic matchers for breadth-first Style cops.

mod calls;
pub use calls::ClassModuleStyleHit;
pub use calls::class_and_module_children_hit;

mod collections;
#[allow(unused_imports)]
pub use collections::matches_empty_heredoc;
pub use collections::matches_hash_syntax;

mod control;
#[allow(unused_imports)]
pub use control::matches_if_with_semicolon;
#[allow(unused_imports)]
pub use control::matches_one_line_conditional;
#[allow(unused_imports)]
pub use control::matches_stabby_lambda_parentheses;
#[allow(unused_imports)]
pub use control::matches_ternary_parentheses;

mod invertible_unless_condition;
pub use invertible_unless_condition::matches_invertible_unless_condition;

mod percent;
#[allow(unused_imports)]
pub use percent::matches_bare_percent_literals;
#[allow(unused_imports)]
pub use percent::matches_command_literal;
#[allow(unused_imports)]
pub use percent::matches_percent_q_literals;

mod string_literals;
pub(crate) use string_literals::double_quotes_required;
pub use string_literals::matches_string_literals;

mod redundant_misc;
#[allow(unused_imports)]
pub use redundant_misc::matches_redundant_capital_w;

mod identical_branches;
pub use identical_branches::identical_branch_nodes;
#[allow(unused_imports)]
pub use identical_branches::matches_identical_conditional_branches;

mod explicit_block_argument;
pub use explicit_block_argument::matches_explicit_block_argument;
