//! Expression unique-index column extraction (RuboCop parity).

use std::collections::HashSet;

fn between_quotes(s: &str) -> Option<&str> {
    let quote = s.as_bytes().first().copied().filter(|c| *c == b'"' || *c == b'\'')?;
    let end = s.as_bytes()[1..].iter().position(|c| *c == quote)? + 1;
    Some(&s[1..end])
}

fn quoted_after_t_index(line: &str) -> Option<&str> {
    let rest = line[line.find("t.index ")? + "t.index ".len()..].trim_start();
    (!rest.starts_with('[')).then(|| between_quotes(rest)).flatten()
}

fn is_col_token(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_lowercase() || c == '_')
        && !matches!(
            s,
            "lower" | "upper" | "text" | "varchar" | "integer" | "boolean"
        )
}

fn tokens_from_expr(expr: &str) -> HashSet<String> {
    expr.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|s| is_col_token(s))
        .map(str::to_string)
        .collect()
}

/// Expression indexes like `t.index "lower((col)::text), other", unique: true`.
pub(super) fn cols_from_expression(line: &str) -> Option<HashSet<String>> {
    let cols = tokens_from_expr(quoted_after_t_index(line)?);
    (!cols.is_empty()).then_some(cols)
}
