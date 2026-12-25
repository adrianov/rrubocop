//! Line-text helpers for Style/DocumentDynamicEvalDefinition: source lines,
//! comment-block merging, and inline-comment stripping.

/// Comment-looking line prefix (`^\s*#` not followed by `{`).
pub(super) fn strip_block_comment(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('#') || trimmed[1..].starts_with('{') {
        return None;
    }
    Some(trimmed[1..].to_string())
}

/// Line contains a `#` that does not start an interpolation.
pub(super) fn has_inline_comment(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes
        .iter()
        .enumerate()
        .any(|(i, &b)| b == b'#' && bytes.get(i + 1) != Some(&b'{'))
}

/// Adjacent comment lines merged into blocks (joined strings).
pub(super) fn comment_blocks(lines: &[(usize, String)]) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut prev_line: Option<usize> = None;
    for (idx, line) in lines {
        let Some(stripped) = strip_block_comment(line) else {
            continue;
        };
        if prev_line.is_some_and(|p| p + 1 == *idx) {
            if let Some(last) = blocks.last_mut() {
                last.push('\n');
                last.push_str(&stripped);
            }
        } else {
            blocks.push(stripped.clone());
        }
        prev_line = Some(*idx);
    }
    blocks
}

pub(super) fn source_lines(source: &crate::parse::source::SourceFile) -> Vec<String> {
    String::from_utf8_lossy(source.as_bytes())
        .lines()
        .map(str::to_string)
        .collect()
}

/// Remove trailing comments from each line (`/\s*#(?!{).*/`).
pub(super) fn strip_inline_comments(text: &str) -> String {
    text.lines()
        .map(|line| &line[..inline_comment_cut(line)])
        .collect::<Vec<_>>()
        .join("\n")
}

fn inline_comment_cut(line: &str) -> usize {
    let bytes = line.as_bytes();
    bytes
        .iter()
        .enumerate()
        .find(|(i, b)| **b == b'#' && bytes.get(i + 1) != Some(&b'{'))
        .map_or(line.len(), |(i, _)| i)
}
