//! Style/NumericLiterals — underscores every 3 digits in large numbers.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod reformat;

use reformat::formatted_literal;

pub struct NumericLiterals;

const MSG: &str =
    "Use underscores(_) as thousands separator and separate every 3 digits with them.";

fn config_list(config: &CopConfig, key: &str) -> Vec<String> {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|x| match x {
                    serde_yml::Value::String(s) => Some(s.clone()),
                    serde_yml::Value::Number(n) => Some(n.to_string()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Digits before any `.`/`e`/`E`, with a leading sign removed.
fn integer_part(source: &SourceFile, node: Node<'_>) -> String {
    let text = node_text(source, node);
    let text = text.trim_start_matches(['+', '-']);
    text.split(['.', 'e', 'E']).next().unwrap_or("").to_string()
}

/// Length of the digit run after an `_` at `i`, capped at 2.
fn digit_run_after(bytes: &[u8], i: usize) -> usize {
    let mut d = 0;
    while i + 1 + d < bytes.len() && bytes[i + 1 + d].is_ascii_digit() && d < 2 {
        d += 1;
    }
    d
}

/// Backtrack 2 → 1 like the regex does; strict mode also accepts the `$` anchor.
fn run_border_offense(bytes: &[u8], i: usize, d: usize, strict: bool) -> bool {
    for take in (1..=d).rev() {
        let next = i + 1 + take;
        if next >= bytes.len() {
            if strict {
                return true; // `$` anchor
            }
            continue;
        }
        if bytes[next] == b'_' {
            return true;
        }
    }
    false
}

/// `_\d{1,2}_` (non-strict) or `_\d{1,2}(_|$)` (strict) over the digit groups.
fn short_group_offense(int: &str, strict: bool) -> bool {
    let bytes = int.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'_' {
            let d = digit_run_after(bytes, i);
            if d > 0 && run_border_offense(bytes, i, d, strict) {
                return true;
            }
        }
    }
    false
}

fn has_four_digit_run(int: &str) -> bool {
    let mut run = 0;
    for b in int.bytes() {
        if b.is_ascii_digit() {
            run += 1;
            if run >= 4 {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

fn matches_allowed_pattern(int: &str, patterns: &[String]) -> bool {
    patterns
        .iter()
        .any(|p| regex::Regex::new(&format!("\\A{p}\\z")).is_ok_and(|re| re.is_match(int)))
}

fn offense_span<'a>(source: &'a SourceFile, node: Node<'a>) -> (usize, usize) {
    // RuboCop's int node includes a folded negative sign (`-10000`).
    if let Some(parent) = node.parent() {
        if parent.kind() == "unary" {
            let op = parent.child_by_field_name("operator");
            if op.is_some_and(|o| node_bytes(source, o) == b"-")
                && parent
                    .child_by_field_name("operand")
                    .is_some_and(|o| o.id() == node.id())
            {
                return (parent.start_byte(), node.end_byte());
            }
        }
    }
    (node.start_byte(), node.end_byte())
}

fn allowed(int: &str, config: &CopConfig) -> bool {
    config_list(config, "AllowedNumbers")
        .iter()
        .any(|n| n.as_str() == int)
        || matches_allowed_pattern(int, &config_list(config, "AllowedPatterns"))
}

/// The int part when the literal needs an offense, else `None`.
fn flagged_int_part<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<String> {
    let int = integer_part(source, node);
    if int.is_empty() || int.starts_with('0') || allowed(&int, config) {
        return None;
    }
    if int.len() < config.get_usize("MinDigits", 5) {
        return None;
    }
    let strict = config.get_bool("Strict", false);
    let bad = int.chars().all(|c| c.is_ascii_digit())
        || has_four_digit_run(&int)
        || short_group_offense(&int, strict);
    bad.then_some(int)
}

impl Cop for NumericLiterals {
    fn name(&self) -> &'static str {
        "Style/NumericLiterals"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["integer", "float"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if flagged_int_part(source, node, config).is_none() {
            return;
        }
        let (start, end) = offense_span(source, node);
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, MSG.to_string());
        if let Some(corr) = corrections.as_deref_mut() {
            // The digits themselves are replaced; a unary minus stays intact.
            corr.push(Correction {
                start: node.start_byte(),
                end: node.end_byte(),
                replacement: formatted_literal(source, node),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
            let _ = (start, end);
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(NumericLiterals, "cops/style/numeric_literals");
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn min_digits_six() {
        let config = cfg("MinDigits", serde_yml::Value::from(6));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NumericLiterals,
            b"10000\n",
            config.clone(),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &NumericLiterals,
            b"1000000\n^^^^^^^ Style/NumericLiterals: Use underscores(_) as thousands separator and separate every 3 digits with them.\n",
            config,
        );
    }

    #[test]
    fn strict_flags_short_groups() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &NumericLiterals,
            b"10_000_00\n^^^^^^^^^ Style/NumericLiterals: Use underscores(_) as thousands separator and separate every 3 digits with them.\n",
            cfg("Strict", serde_yml::Value::from(true)),
        );
    }

    #[test]
    fn allowed_numbers_exempt() {
        let config = cfg("AllowedNumbers", serde_yml::Value::from(vec!["123456"]));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &NumericLiterals,
            b"123456\n",
            config,
        );
    }
}
