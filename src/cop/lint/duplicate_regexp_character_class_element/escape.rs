//! Escape-sequence lengths inside character classes.

use super::scan::{is_octal, Body};

/// Length of the escape sequence starting at `i` (backslash included).
pub(super) fn escape_len(bytes: &Body, i: usize, end: usize) -> usize {
    if i + 1 >= end {
        return 1;
    }
    match bytes[i + 1].1 {
        b'x' | b'u' => hex_escape_len(bytes, i, end),
        c if is_octal(c) => octal_escape_len(bytes, i),
        _ => 2,
    }
}

/// `\x{…}` / `\u{…}` braces, or `\xHH` (2 digits) / `\uHHHH` (4 digits).
fn hex_escape_len(bytes: &Body, i: usize, end: usize) -> usize {
    if bytes.get(i + 2).map(|p| p.1) == Some(b'{') {
        return brace_hex_len(bytes, i, i + 3, end);
    }
    let max_digits = if bytes[i + 1].1 == b'u' { 4 } else { 2 };
    2 + digit_run(bytes, i + 2, max_digits)
}

/// Span to the closing `}` of a `\x{…}`-style escape, `}` included.
fn brace_hex_len(bytes: &Body, start: usize, mut j: usize, end: usize) -> usize {
    while j < end && bytes[j].1 != b'}' {
        j += 1;
    }
    (j + 1).min(end) - start
}

/// Longest hex-digit run after `\x`/`\u`, capped by the escape's width.
fn digit_run(bytes: &Body, start: usize, max: usize) -> usize {
    let mut len = 0;
    while len < max
        && bytes
            .get(start + len)
            .map(|p| p.1)
            .is_some_and(|b| b.is_ascii_hexdigit())
    {
        len += 1;
    }
    len
}

/// `\NNN` octal continuation length (max 3 digits).
fn octal_escape_len(bytes: &Body, i: usize) -> usize {
    let mut len = 2;
    while len < 4 && bytes.get(i + len).map(|p| p.1).is_some_and(is_octal) {
        len += 1;
    }
    len
}
