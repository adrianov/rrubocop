use super::*;

pub(super) fn block_param_name(source: &SourceFile, block: Node<'_>) -> Option<String> {
    let params = block.child_by_field_name("parameters")?;
    let mut cur = params.walk();
    params
        .named_children(&mut cur)
        .find(|c| c.kind() == "identifier")
        .map(|c| node_text(source, c).to_string())
}

/// `lvasgn i` anywhere in the block: the argument is reassigned, no fix.
pub(super) fn block_reassigns_param(source: &SourceFile, node: Node<'_>, name: &str) -> bool {
    if node.kind() == "block" || node.kind() == "do_block" {
        return false;
    }
    if node.kind() == "assignment" {
        if let Some(left) = node.child_by_field_name("left") {
            if left.kind() == "identifier" && node_text(source, left) == name {
                return true;
            }
        }
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|child| block_reassigns_param(source, child, name))
}

/// Replace `1.times do |i| … end` with the body, substituting the block
/// argument with `0` and dedenting (RuboCop `fix_indentation`).
pub(super) fn strip_count(source: &SourceFile, block: Node<'_>, body: Node<'_>) -> usize {
    let indent = body.start_byte() - line_start_of(source, body.start_byte());
    indent.saturating_sub(block.start_byte() - line_start_of(source, block.start_byte()))
}

pub(super) fn replacement_text(source: &SourceFile, block: Node<'_>, body: Node<'_>) -> String {
    let block_arg = block_param_name(source, block);
    match &block_arg {
        Some(name) if block_reassigns_param(source, body, name) => String::new(),
        _ => match &block_arg {
            Some(name) => replace_word(&node_text(source, body), name, "0"),
            None => node_text(source, body).to_string(),
        },
    }
}

fn strippable(line: &str, strip: usize) -> bool {
    line.len() >= strip && line.as_bytes()[..strip].iter().all(|b| b.is_ascii_whitespace())
}

pub(super) fn dedented(text: &str, strip: usize) -> String {
    let mut out = String::with_capacity(text.len());
    let total = text.split('\n').count();
    for (idx, line) in text.split('\n').enumerate() {
        if idx > 0 && strippable(line, strip) {
            out.push_str(&line[strip..]);
        } else {
            out.push_str(line);
        }
        if idx + 1 < total {
            out.push('\n');
        }
    }
    out
}

/// Replace `1.times do |i| … end` with the body, substituting the block
/// argument with `0` and dedenting (RuboCop `fix_indentation`).
pub(super) fn block_replacement(source: &SourceFile, block: Node<'_>) -> Option<String> {
    let body = block.child_by_field_name("body")?;
    let body_text = node_text(source, body);
    if body_text.bytes().all(|b| b.is_ascii_whitespace()) {
        return None;
    }
    let text = replacement_text(source, block, body);
    if text.is_empty() {
        return None;
    }
    Some(dedented(&text, strip_count(source, block, body)))
}

pub(super) fn word_replacement(text: &str, from: &str, to: &str, i: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let word_start = i == 0 || !is_word_byte(bytes[i - 1]);
    if !word_start || !text[i..].starts_with(from) {
        return None;
    }
    let end = i + from.len();
    let word_end = end == bytes.len() || !is_word_byte(bytes[end]);
    word_end.then(|| (to.to_string(), end))
}

pub(super) fn replace_word(text: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if let Some((replacement, next)) = word_replacement(text, from, to, i) {
            out.push_str(&replacement);
            i = next;
            continue;
        }
        let ch = text[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

pub(super) fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
