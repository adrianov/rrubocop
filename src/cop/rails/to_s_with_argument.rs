//! Rails/ToSWithArgument — `to_s(:db)` instead of `to_formatted_s(:db)`.
//!
//! Reference: rubocop-rails 2.32.0 Rails/ToSWithArgument.
//! Flags Active Support's extended format types passed to `#to_s`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ToSWithArgument;

const MSG: &str = "Use `to_formatted_s` instead.";
const REPLACEMENT: &str = "to_formatted_s";

/// Format types Active Support extends `#to_s` with (Array/Date/DateTime/
/// Numeric/Range/Time conversions and TimeWithZone).
const EXTENDED_FORMAT_TYPES: &[&[u8]] = &[
    b"currency",
    b"db",
    b"delimited",
    b"human",
    b"human_size",
    b"inspect",
    b"iso8601",
    b"long",
    b"long_ordinal",
    b"nsec",
    b"number",
    b"percentage",
    b"phone",
    b"rfc822",
    b"rounded",
    b"short",
    b"time",
    b"usec",
];

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 7.0) >= 7.0
}

/// Symbol argument value with the leading `:` stripped (`:db` → `db`).
fn symbol_value<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    let kind = node.kind();
    if kind != "simple_symbol" && kind != "symbol" {
        return None;
    }
    Some(node_bytes(source, node).strip_prefix(b":").unwrap_or(node_bytes(source, node)))
}

fn extended_to_s(source: &SourceFile, node: Node<'_>) -> bool {
    argument_nodes(node)
        .first()
        .and_then(|arg| symbol_value(source, *arg))
        .is_some_and(|value| EXTENDED_FORMAT_TYPES.contains(&value))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !extended_to_s(source, node) {
        return None;
    }
    let method = method_node(node)?;
    Some(
        Hit::new(method.start_byte(), method.end_byte(), MSG.to_string())
            .edit(method.start_byte(), method.end_byte(), REPLACEMENT),
    )
}

impl Cop for ToSWithArgument {
    fn name(&self) -> &'static str {
        "Rails/ToSWithArgument"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        // The cop is `Safe: false` — `to_s` may not be Active Support's.
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_s"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if !rails_ok(config) {
            return;
        }
        emit_opt(self, source, offense(source, node), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ToSWithArgument, "cops/rails/to_s_with_argument");

    #[test]
    fn disabled_below_rails_7() {
        let mut config = CopConfig::default();
        config.options.insert("TargetRailsVersion".into(), serde_yml::Value::from(6.1));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ToSWithArgument,
            b"time.to_s(:db)\n",
            config,
        );
    }
}
