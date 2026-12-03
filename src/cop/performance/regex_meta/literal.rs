//! Source-text rendering of a Ruby string literal.

/// RuboCop `to_string_literal`: single quotes unless the text needs an escape.
pub fn to_string_literal(text: &str) -> String {
    if needs_double_quotes(text) {
        return inspect(text);
    }
    format!("'{}'", text.replace('\\', "\\\\"))
}

fn needs_double_quotes(text: &str) -> bool {
    text.contains('\'')
        || text.chars().any(|c| c.is_control())
        || ["#{", "#$", "#@"].iter().any(|p| text.contains(p))
}

fn push_escaped(out: &mut String, ch: char, next: Option<char>) {
    match ch {
        '"' | '\\' => out.extend(['\\', ch]),
        '#' if next.is_some_and(|c| "{$@".contains(c)) => out.push_str("\\#"),
        '\n' => out.push_str("\\n"),
        '\t' => out.push_str("\\t"),
        '\r' => out.push_str("\\r"),
        '\x1b' => out.push_str("\\e"),
        c if c.is_control() => out.push_str(&format!("\\x{:02X}", c as u32)),
        c => out.push(c),
    }
}

fn inspect(text: &str) -> String {
    let mut out = String::from("\"");
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        push_escaped(&mut out, ch, chars.peek().copied());
    }
    out.push('"');
    out
}
