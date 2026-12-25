//! Lint/ShadowedArgument — argument reassigned before it was ever used.
//!
//! Reference: rubocop-1.77.0 lib/rubocop/cop/lint/shadowed_argument.rb
//! (built on RuboCop's VariableForce). Options: `IgnoreImplicitReferences`.
//!
//! This port scans each method/block scope with its own event walk:
//! parameter declarations, reads (bare/shorthand-hash identifiers plus bare
//! `super` implicit reads) and writes (plain, masgn targets, shorthand).
//! Verified semantics:
//! * underscore-prefixed arguments are tracked;
//! * shorthand (`a ||= 1`) and branch/block-nested reassignments never
//!   pinpoint the offense — they only drop the known location;
//! * the first clean top-level reassignment is reported unless any read
//!   (including `super` implicit ones) precedes it.

use std::collections::HashSet;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

mod collector;

use collector::{Collector, split_params};

/// Lint/ShadowedArgument.
pub struct ShadowedArgument;

const MSG: &str = "Argument `%s` was shadowed by a local variable before it was used.";

const PARAM_CONTAINERS: [&str; 3] = ["method_parameters", "block_parameters", "lambda_parameters"];

#[derive(Debug)]
pub(super) enum Kind {
    Read {
        implicit: bool,
    },
    Write {
        /// Offense span when the location is known.
        target: (usize, usize),
        /// Full assignment span (for the RHS usage check).
        big: (usize, usize),
        op: bool,
        in_branch: bool,
    },
}

#[derive(Debug)]
pub(super) struct Event {
    pub(super) byte: usize,
    /// Owning argument name; events are matched per argument.
    pub(super) name: String,
    pub(super) kind: Kind,
}

#[derive(Debug)]
pub(super) struct ArgInfo {
    pub(super) name: String,
    pub(super) decl: (usize, usize),
}

fn scope_args(source: &SourceFile, scope: Node<'_>) -> (Vec<ArgInfo>, Vec<String>) {
    let Some(container) = scope.child_by_field_name("parameters") else {
        return (Vec::new(), Vec::new());
    };
    let (params, locals) = split_params(source, container);
    let args = params
        .into_iter()
        .filter(|(name, _, _)| !name.is_empty())
        .map(|(name, start, end)| ArgInfo {
            name,
            decl: (start, end),
        })
        .collect();
    let shadow = locals.into_iter().map(|(n, _, _)| n).collect();
    (args, shadow)
}

fn analyze_scope(
    cop: &ShadowedArgument,
    source: &SourceFile,
    scope: Node<'_>,
    ignore_implicit: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (args, block_locals) = scope_args(source, scope);
    if args.is_empty() {
        return;
    }
    let method_scope = matches!(scope.kind(), "method" | "singleton_method");
    let events = collect_events(source, scope, scope.id(), &args, method_scope, block_locals);
    check_events(cop, source, &args, &events, ignore_implicit, diagnostics);
}

/// Sorted event stream for one scope body (parameters are declarations).
fn collect_events(
    source: &SourceFile,
    scope: Node<'_>,
    scope_id: usize,
    args: &[ArgInfo],
    method_scope: bool,
    block_locals: Vec<String>,
) -> Vec<Event> {
    let mut collector = Collector::new(source, args, method_scope, scope_id);
    let mut shadow: HashSet<String> = block_locals.into_iter().collect();
    // walk the body only (parameters are declarations)
    let mut cur = scope.walk();
    let body: Vec<Node<'_>> = scope
        .children(&mut cur)
        .filter(|c| !PARAM_CONTAINERS.contains(&c.kind()))
        .collect();
    for child in body {
        collector.walk(child, &mut shadow);
    }
    collector.events.sort_by_key(|e| e.byte);
    collector.events
}

fn check_events(
    cop: &ShadowedArgument,
    source: &SourceFile,
    args: &[ArgInfo],
    events: &[Event],
    ignore_implicit: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for arg in args {
        let reads: Vec<&Event> = events
            .iter()
            .filter(|e| e.name == arg.name && matches!(e.kind, Kind::Read { .. }))
            .collect();
        if reads.is_empty() {
            continue;
        }
        let writes: Vec<&Event> = events
            .iter()
            .filter(|e| e.name == arg.name && matches!(e.kind, Kind::Write { .. }))
            .collect();
        shadowing_assignment(arg, &reads, &writes, ignore_implicit, |span, message| {
            let (line, col) = source.offset_to_line_col(span.0);
            diagnostics.push(cop.diagnostic(source, line, col, message));
        });
    }
}

fn shadowing_assignment(
    arg: &ArgInfo,
    reads: &[&Event],
    writes: &[&Event],
    ignore_implicit: bool,
    mut report: impl FnMut((usize, usize), String),
) {
    let mut location_known = true;
    for write in writes {
        let Kind::Write {
            target,
            big,
            op,
            in_branch,
        } = &write.kind
        else {
            continue;
        };
        if *op {
            location_known = false;
            continue;
        }
        // Reference order: branch/block nesting drops the known location
        // before the RHS usage check decides anything.
        if *in_branch {
            location_known = false;
            continue;
        }
        // An assignment whose RHS reads the argument drops the known
        // location (later reports fall back to the declaration).
        if reads_used_within(reads, big) {
            location_known = false;
            continue;
        }
        if !reads_veto(reads, target.0, ignore_implicit) {
            let span = if location_known { *target } else { arg.decl };
            report(span, MSG.replace("%s", &arg.name));
        }
        return;
    }
}

/// Any non-implicit read inside the full assignment span consumes the value.
fn reads_used_within(reads: &[&Event], big: &(usize, usize)) -> bool {
    reads
        .iter()
        .filter(|r| matches!(r.kind, Kind::Read { implicit: false }))
        .any(|r| r.byte >= big.0 && r.byte < big.1)
}

/// Reads before the target veto pinpointing; implicit reads only when the
/// option says they do not count.
fn reads_veto(reads: &[&Event], target: usize, ignore_implicit: bool) -> bool {
    reads.iter().any(|r| match &r.kind {
        Kind::Read { implicit } => r.byte <= target || (*implicit && ignore_implicit),
        Kind::Write { .. } => false,
    })
}

impl Cop for ShadowedArgument {
    fn name(&self) -> &'static str {
        "Lint/ShadowedArgument"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let ignore_implicit = config.get_bool("IgnoreImplicitReferences", false);
        let mut stack = vec![tree.root_node()];
        while let Some(node) = stack.pop() {
            if matches!(
                node.kind(),
                "method" | "singleton_method" | "block" | "do_block" | "lambda"
            ) {
                analyze_scope(self, source, node, ignore_implicit, diagnostics);
            }
            let mut cur = node.walk();
            stack.extend(node.children(&mut cur));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ShadowedArgument, "cops/lint/shadowed_argument");

    /// With `IgnoreImplicitReferences: true`, a zero-arity `super` no longer
    /// vetoes the shadowing assignment.
    #[test]
    fn ignore_implicit_references_option() {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "IgnoreImplicitReferences".into(),
            serde_yml::Value::Bool(true),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ShadowedArgument,
            b"def f(a)\n  a = 42\n  super\nend\n",
            cfg.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ShadowedArgument,
            b"def f(a)\n  a = super\nend\n",
            cfg,
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &ShadowedArgument,
            concat!(
                "def f(a)\n",
                "  a = 42\n",
                "  ^^^^^^ Lint/ShadowedArgument: Argument `a` was shadowed by a local variable before it was used.\n",
                "  super\n",
                "end\n",
            )
            .as_bytes(),
            CopConfig::default(),
        );
    }
}
