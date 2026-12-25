//! Regexp body extraction and capture-group counting for
//! Lint/OutOfRangeRegexpRef.

use tree_sitter::Node;

use crate::parse::source::SourceFile;

pub(super) fn interpolated(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| c.kind() == "interpolation")
}

pub(super) fn regexp_body(source: &SourceFile, node: Node<'_>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cur = node.walk();
    for child in node.named_children(&mut cur) {
        if child.kind() == "interpolation" {
            continue;
        }
        out.extend_from_slice(&source.as_bytes()[child.start_byte()..child.end_byte()]);
    }
    out
}


/// `(named, numbered)` capturing group counts over regexp body bytes.
pub(super) fn captures(bytes: &[u8]) -> (usize, usize) {
    let mut named = 0;
    let mut numbered = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'[' => i = skip_char_class(bytes, i + 1),
            b'(' if bytes.get(i + 1) == Some(&b'?') => {
                i = scan_question_group(bytes, i + 2, &mut named)
            }
            b'(' => {
                numbered += 1;
                i += 1;
            }
            _ => i += 1,
        }
    }
    (named, numbered)
}

fn skip_char_class(bytes: &[u8], mut i: usize) -> usize {
    if bytes.get(i) == Some(&b'^') {
        i += 1;
    }
    if bytes.get(i) == Some(&b']') {
        i += 1; // literal first `]`
    }
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b']' => return i + 1,
            _ => i += 1,
        }
    }
    i
}

fn scan_question_group(bytes: &[u8], mut i: usize, named: &mut usize) -> usize {
    match bytes.get(i) {
        Some(b'#') => {
            while i < bytes.len() {
                let b = bytes[i];
                i += 1;
                if b == b')' {
                    break;
                }
            }
            i
        }
        Some(b'<') | Some(b'\'') => {
            let lookbehind = matches!(bytes.get(i + 1), Some(b'=') | Some(b'!'));
            if !lookbehind {
                *named += 1;
            }
            i + 1
        }
        _ => i,
    }
}
