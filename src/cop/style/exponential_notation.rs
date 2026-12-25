//! Style/ExponentialNotation — consistent exponential notation.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/exponential_notation.rb

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ExponentialNotation;

fn message(style: &str) -> &'static str {
    match style {
        "engineering" => "Use an exponent divisible by 3 and a mantissa >= 0.1 and < 1000.",
        "integral" => "Use an integer as mantissa, without trailing zero.",
        _ => "Use a mantissa >= 1 and < 10.",
    }
}

fn scientific(mantissa: &str) -> bool {
    regex::Regex::new(r"^-?[1-9](\.\d*[0-9])?$").unwrap().is_match(mantissa)
}

/// Integral exponent value, or None when `exponent` is not a plain integer.
fn integral_exponent(exponent: &str) -> Option<i64> {
    if !regex::Regex::new(r"^-?\d+$").unwrap().is_match(exponent) {
        return None;
    }
    exponent.parse().ok()
}

fn engineering(mantissa: &str, exponent: &str) -> bool {
    let Some(exp) = integral_exponent(exponent) else {
        return false;
    };
    exp % 3 == 0
        && !regex::Regex::new(r"^-?\d{4}").unwrap().is_match(mantissa)
        && !regex::Regex::new(r"^-?0\d").unwrap().is_match(mantissa)
        && !regex::Regex::new(r"^-?0\.0").unwrap().is_match(mantissa)
}

fn integral(mantissa: &str) -> bool {
    regex::Regex::new(r"^-?[1-9](\d*[1-9])?$").unwrap().is_match(mantissa)
}

fn offense(source: &SourceFile, node: Node<'_>, style: &str) -> bool {
    let text = String::from_utf8_lossy(node_bytes(source, node)).into_owned();
    if !text.contains('e') {
        return false;
    }
    let (mantissa, exponent) = match text.split_once('e') {
        Some(parts) => parts,
        None => return false,
    };
    match style {
        "scientific" => !scientific(mantissa),
        "engineering" => !engineering(mantissa, exponent),
        "integral" => !integral(mantissa),
        _ => false,
    }
}

impl Cop for ExponentialNotation {
    fn name(&self) -> &'static str {
        "Style/ExponentialNotation"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["float"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<Correction>>,
    ) {
        let style = config.get_str("EnforcedStyle", "scientific");
        if offense(source, node, style) {
            let (line, col) = source.offset_to_line_col(node.start_byte());
            let diag = self.diagnostic(source, line, col, message(style).to_string());
            diagnostics.push(diag);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ExponentialNotation, "cops/style/exponential_notation");

    fn config(style: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        cfg
    }

    #[test]
    fn engineering_style_offense() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &ExponentialNotation,
            b"3.2e7\n^^^^ Style/ExponentialNotation: Use an exponent divisible by 3 and a mantissa >= 0.1 and < 1000.\n0.1e5\n^^^^^ Style/ExponentialNotation: Use an exponent divisible by 3 and a mantissa >= 0.1 and < 1000.\n",
            config("engineering"),
        );
    }

    #[test]
    fn engineering_style_no_offense() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ExponentialNotation,
            b"32e6\n10e3\n1.2e6\n1.232e9\n",
            config("engineering"),
        );
    }

    #[test]
    fn integral_style_offense() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &ExponentialNotation,
            b"3.2e7\n^^^^ Style/ExponentialNotation: Use an integer as mantissa, without trailing zero.\n0.1e5\n^^^^^ Style/ExponentialNotation: Use an integer as mantissa, without trailing zero.\n120e4\n^^^^^ Style/ExponentialNotation: Use an integer as mantissa, without trailing zero.\n",
            config("integral"),
        );
    }

    #[test]
    fn integral_style_no_offense() {
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &ExponentialNotation,
            b"32e6\n1e4\n12e5\n",
            config("integral"),
        );
    }
}
