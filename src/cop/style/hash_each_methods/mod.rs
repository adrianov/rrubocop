//! Style/HashEachMethods — `keys.each`/`values.each` and unused `each` block args.

mod guards;
mod kv;
mod usage;

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use guards::{block_call, handleable, param_names, params_of, text};
use usage::usage;
use kv::{check_block_pass, kv_each, register_kv};

pub struct HashEachMethods;

impl Cop for HashEachMethods {
    fn name(&self) -> &'static str {
        "Style/HashEachMethods"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"each"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if matches!(node.kind(), "call" | "command" | "command_call") {
            check_block_pass(self, source, node, config, diagnostics, corrections.as_deref_mut());
            return;
        }
        if !matches!(node.kind(), "block" | "do_block") || !handleable(source, node) {
            return;
        }
        if let Some((target, method)) = kv_each(source, node) {
            // AllowedReceivers gate (reference: `Thread.current` by default).
            if let Some(root) = crate::cop::shared::call_receiver(target)
                .and_then(crate::cop::shared::call_receiver)
            {
                if guards::allowed_receiver(source, root, config) {
                    return;
                }
            }
            register_kv(self, source, target, method, config, diagnostics, corrections.as_deref_mut());
            return;
        }
        check_each_arguments(self, source, node, diagnostics, corrections.as_deref_mut());
    }
}

/// `hash.each { |k, unused| p k }` — unused block argument detection.
fn check_each_arguments(
    cop: &HashEachMethods,
    source: &SourceFile,
    block: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let Some(call) = each_call_of(source, block) else {
        return;
    };
    let Some((key, value)) = pair_params(block) else {
        return;
    };
    let Some((value_used, key_used)) = usage(source, block, key, value) else {
        return;
    };
    // Reference registers only when exactly one argument is unused.
    if value_used == key_used {
        return;
    }
    let (prefer, unused_range, unused_code) = unused_plan(source, value_used, key, value);
    report_unused(
        cop,
        source,
        call,
        prefer,
        unused_range,
        &unused_code,
        corrections,
        diagnostics,
    );
}

/// The `each` call owning the block.
fn each_call_of<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<Node<'a>> {
    let call = block_call(block)?;
    (call_method_name(source, call) == Some(b"each")).then_some(call)
}

/// Exactly two simple params (`|k, v|`, `|k, *rest|`, …) of the block.
fn pair_params<'a>(block: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    let params = params_of(block)?;
    let args = param_names(params);
    (args.len() == 2 && args.iter().all(|a| matches!(a.kind(), "identifier" | "restarg")))
        .then(|| (args[0], args[1]))
}

/// (prefer, unused-argument byte range, unused argument source).
fn unused_plan(
    source: &SourceFile,
    value_used: bool,
    key: Node<'_>,
    value: Node<'_>,
) -> (&'static str, (usize, usize), String) {
    if value_used {
        ("each_value", (key.start_byte(), value.start_byte()), text(source, key))
    } else {
        ("each_key", (key.end_byte(), value.end_byte()), text(source, value))
    }
}

/// Whole-call offense anchoring the unused argument + selector swap.
fn report_unused(
    cop: &HashEachMethods,
    source: &SourceFile,
    call: Node<'_>,
    prefer: &str,
    unused_range: (usize, usize),
    unused_code: &str,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let method =
        String::from_utf8_lossy(call_method_name(source, call).unwrap_or(b"each")).into_owned();
    let message = format!(
        "Use `{prefer}` instead of `{method}` and remove the unused `{unused_code}` block argument."
    );
    // Reference anchors the unused-argument offense at the whole call.
    let (line, col) = source.offset_to_line_col(call.start_byte());
    let mut diag = cop.diagnostic(source, line, col, message);
    if let Some(corr) = corrections.as_deref_mut() {
        push_unused_edits(cop, call, prefer, unused_range, corr);
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

/// Selector swap plus deletion of the unused argument.
fn push_unused_edits(
    cop: &HashEachMethods,
    call: Node<'_>,
    prefer: &str,
    unused_range: (usize, usize),
    corr: &mut Vec<Correction>,
) {
    if let Some(sel) = method_node(call) {
        corr.push(Correction {
            start: sel.start_byte(),
            end: sel.end_byte(),
            replacement: prefer.to_string(),
            cop_name: cop.name(),
            cop_index: 0,
        });
    }
    corr.push(Correction {
        start: unused_range.0,
        end: unused_range.1,
        replacement: String::new(),
        cop_name: cop.name(),
        cop_index: 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(HashEachMethods, "cops/style/hash_each_methods");

    fn allowed_receivers(names: &[&str]) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "AllowedReceivers".into(),
            serde_yml::Value::from(names.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        );
        cfg
    }

    #[test]
    fn allowed_receiver_is_skipped() {
        // AllowedReceivers compare the receiver source exactly.
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &HashEachMethods,
            b"foo.keys.each { |v| p v }\nThread.current.values.each { |v| p v }\n",
            allowed_receivers(&["foo", "Thread.current"]),
        );
    }

    #[test]
    fn non_allowed_receiver_flags() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &HashEachMethods,
            b"foo.keys.each { |v| p v }\n    ^^^^^^^^ Style/HashEachMethods: Use `each_key` instead of `keys.each`.\n",
            allowed_receivers(&["other"]),
        );
    }
}
