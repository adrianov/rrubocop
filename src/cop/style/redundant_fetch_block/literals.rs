//! Magic-comment scanning for Style/RedundantFetchBlock.

use crate::parse::source::SourceFile;

pub(crate) fn frozen_string_literals_enabled(source: &SourceFile) -> bool {
    let bytes = source.as_bytes();
    let mut pos = 0usize;
    loop {
        let line_end = line_end(bytes, pos);
        let line = trim_ascii(&bytes[pos..line_end]);
        if code_line(line) {
            return false; // code reached: magic comment zone ended
        }
        if let Some(value) = magic_comment_value(line) {
            return value;
        }
        if line_end >= bytes.len() {
            return false;
        }
        pos = line_end + 1;
    }
}

fn line_end(bytes: &[u8], from: usize) -> usize {
    bytes[from..]
        .iter()
        .position(|&b| b == b'\n')
        .map(|p| from + p)
        .unwrap_or(bytes.len())
}

fn code_line(line: &[u8]) -> bool {
    !line.is_empty() && !line.starts_with(b"#")
}

fn magic_comment_value(line: &[u8]) -> Option<bool> {
    let rest = trim_ascii(line.strip_prefix(b"#")?);
    let idx = find_sub(rest, b"frozen_string_literal:")?;
    Some(trim_ascii(&rest[idx + b"frozen_string_literal:".len()..]) == b"true")
}

pub(crate) fn trim_ascii(bytes: &[u8]) -> &[u8] {
    let mut start = 0;
    let mut end = bytes.len();
    while start < end && is_ignored_space(bytes[start]) {
        start += 1;
    }
    while end > start && is_ignored_space(bytes[end - 1]) {
        end -= 1;
    }
    &bytes[start..end]
}

fn is_ignored_space(b: u8) -> bool {
    b == b' ' || b == b'\t' || b == b'\r'
}

fn find_sub(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
}
