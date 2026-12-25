//! Numeric literal reformatting: underscore grouping every 3 digits.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

/// Reformat the digit groups: `_` every 3 from the right, sign preserved.
pub(super) fn format_int_part(int: &str) -> String {
    let (sign, digits) = if let Some(rest) = int.strip_prefix('-') {
        ("-", rest)
    } else {
        ("", int)
    };
    let grouped = group_thousands(digits);
    format!("{sign}{grouped}")
}

fn group_thousands(digits: &str) -> String {
    let bytes = digits.as_bytes();
    let mut out = String::new();
    let len = bytes.len();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            out.push('_');
        }
        out.push(*b as char);
    }
    out
}

/// Full literal with the integer part regrouped; `.`/`e`/`E` suffix preserved.
pub(super) fn formatted_literal(source: &SourceFile, node: Node<'_>) -> String {
    let source_text = node_text(source, node);
    // split on the first delimiter (. / e / E), preserving the suffix
    let split_at = source_text.find(['.', 'e', 'E']);
    match split_at {
        Some(idx) => {
            let (int_part, rest) = source_text.split_at(idx);
            let delimiter = rest.as_bytes()[0] as char;
            let additional = &rest[1..];
            let int_part = int_part.trim_start_matches('+');
            format!("{}{delimiter}{additional}", format_int_part(int_part))
        }
        None => {
            let int_part = source_text.trim_start_matches('+');
            format_int_part(int_part)
        }
    }
}
