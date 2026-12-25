//! Rails/StrongParametersExpect — use `params.expect(...)` for strong parameters.
//!
//! Reference: rubocop-rails 2.32.0 Rails/StrongParametersExpect.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StrongParametersExpect;

mod matching;

fn is_call_kind(kind: &str) -> bool {
    matches!(kind, "call" | "command" | "command_call")
}

fn method_is(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    call_method_name(source, node) == Some(name)
}

/// Unquoted string-literal content: `require("user")` -> `user`.
fn string_literal_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let mut cur = node.walk();
    let kids: Vec<Node<'_>> = node.named_children(&mut cur).collect();
    if !kids.iter().all(|c| c.kind() == "string_content") {
        return None;
    }
    let mut out = Vec::new();
    for kid in kids {
        out.extend_from_slice(node_bytes(source, kid));
    }
    Some(String::from_utf8_lossy(&out).into_owned())
}

/// Literal "value" forms (`:sym`, `"str"`, numbers) use `key: ` separators.
fn literal_value_text(source: &SourceFile, node: Node<'_>) -> Option<String> {
    match node.kind() {
        "simple_symbol" | "symbol" => {
            Some(String::from_utf8_lossy(node_bytes(source, node).strip_prefix(b":")?).into_owned())
        }
        "string" => string_literal_text(source, node),
        "integer" | "float" | "true" | "false" | "nil" => {
            Some(String::from_utf8_lossy(node_bytes(source, node)).into_owned())
        }
        _ => None,
    }
}

/// `require_key`: `:user` -> `user: `, dynamic -> `source => `.
fn require_key(source: &SourceFile, require: Node<'_>) -> Option<String> {
    let args = argument_nodes(require);
    let first = args.first()?;
    Some(match literal_value_text(source, *first) {
        Some(value) => format!("{value}: "),
        None => format!("{} => ", node_text(source, *first)),
    })
}

/// Comma-joined permit argument text.
fn permit_args_text(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Bracket edits wrapping the permit args as `key[...]`.
fn key_bracket_edits(key: &str, args: &[Node<'_>]) -> Option<Vec<(usize, usize, String)>> {
    let first = *args.first()?;
    let last = *args.last()?;
    Some(vec![
        (first.start_byte(), first.start_byte(), format!("{key}[")),
        (last.end_byte(), last.end_byte(), "]".to_string()),
    ])
}

/// Edits flattening `.require(k).permit(...)` into `.expect(key: [...])`.
fn require_permit_edits(
    _source: &SourceFile,
    node: Node<'_>,
    case: &matching::RequirePermit<'_>,
    key: &str,
) -> Option<Vec<(usize, usize, String)>> {
    let permit_method = node.child_by_field_name("method")?;
    // Remove `.require(key)` after `params`.
    let params_end = call_receiver(case.require)?.end_byte();
    let mut edits = vec![
        (params_end, case.require.end_byte(), String::new()),
        (
            permit_method.start_byte(),
            permit_method.end_byte(),
            "expect".to_string(),
        ),
    ];
    edits.extend(key_bracket_edits(key, &case.permit_args)?);
    Some(edits)
}

/// `require(key).permit(args...)` → `expect(key: [args...])` hit.
fn require_permit_hit(
    source: &SourceFile,
    node: Node<'_>,
    case: &matching::RequirePermit<'_>,
) -> Option<Hit> {
    let key = require_key(source, case.require)?;
    let args_text = permit_args_text(source, &case.permit_args);
    let prefer = format!("expect({key}[{args_text}])");
    let require_method = case.require.child_by_field_name("method")?;
    let mut hit = Hit::new(
        require_method.start_byte(),
        node.end_byte(),
        format!("Use `{prefer}` instead."),
    );
    hit.edits = require_permit_edits(source, node, case, &key)?;
    Some(hit)
}

/// `permit(hash).require(key)` → `expect(hash)` hit.
fn permit_require_hit(
    source: &SourceFile,
    node: Node<'_>,
    case: &matching::PermitRequire<'_>,
) -> Option<Hit> {
    let prefer = format!("expect({})", node_text(source, case.hash_arg));
    let permit_method = case.permit.child_by_field_name("method")?;
    let mut hit = Hit::new(
        permit_method.start_byte(),
        node.end_byte(),
        format!("Use `{prefer}` instead."),
    );
    hit.edits
        .push((case.permit.end_byte(), node.end_byte(), String::new()));
    hit.edits.push((
        permit_method.start_byte(),
        permit_method.end_byte(),
        "expect".to_string(),
    ));
    Some(hit)
}

fn offense_hit(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if let Some(case) = matching::match_require_permit(source, node) {
        // require(key).permit(args...) -> expect(key: [args...])
        require_permit_hit(source, node, &case)
    } else if let Some(case) = matching::match_permit_require(source, node) {
        // permit(hash).require(key) -> expect(hash)
        permit_require_hit(source, node, &case)
    } else {
        None
    }
}

/// `minimum_target_rails_version 8.0` — no lockfile value means a current Rails.
fn rails_version_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 8.0) >= 8.0
}

fn check_call(
    cop: &dyn Cop,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if !rails_version_ok(config) {
        return;
    }
    emit_opt(
        cop,
        source,
        offense_hit(source, node),
        diagnostics,
        corrections,
    );
}

impl Cop for StrongParametersExpect {
    fn name(&self) -> &'static str {
        "Rails/StrongParametersExpect"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/controllers/**/*.rb"]
    }

    fn default_enabled(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"require", b"permit"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        StrongParametersExpect,
        "cops/rails/strong_parameters_expect"
    );
}
