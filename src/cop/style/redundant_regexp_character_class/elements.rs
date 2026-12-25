//! Redundancy verdicts for scanned character-class elements.

use crate::cop::style::redundant_regexp_character_class::class_scan::{ClassScan, Elem, ElemKind};

const REQUIRES_ESCAPE_OUTSIDE: &[u8] = b".*+?{}()|$";

pub(crate) fn elem_text(bytes: &[u8], content: std::ops::Range<usize>, elem: &Elem) -> String {
    String::from_utf8_lossy(&bytes[content.start + elem.start..content.start + elem.end])
        .into_owned()
}

/// An element is redundant when it means the same thing outside the class.
pub(crate) fn redundant(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    _class: &ClassScan,
    elem: &Elem,
) -> bool {
    let text = elem_text(bytes, content, elem);
    !escape_stays_inside(&text) && element_survives_outside(&text)
}

/// Escapes whose meaning differs (or spans) outside a class.
fn escape_stays_inside(text: &str) -> bool {
    text == "\\b" || is_backreference_octal(text) || is_multi_codepoint(text)
}

/// Octal escapes `\1..\\7` are backreferences outside a class.
fn is_backreference_octal(text: &str) -> bool {
    text.len() == 2
        && text.starts_with('\\')
        && matches!(text.as_bytes()[1], b'1'..=b'7')
}

/// `\u{...}` with several codepoints stays inside a class.
fn is_multi_codepoint(text: &str) -> bool {
    if !text.starts_with("\\u{") {
        return false;
    }
    let inner = &text[3..text.len() - 1];
    inner.split_whitespace().count() >= 2
}

/// Plain chars that survive unescaped outside a class keep their meaning;
/// escapes (non-excluded, above) always do — `\d` outside == `[\d]` inside.
/// Metachar literals (`*`/`.`/`+`/…) need the class to keep their escape.
fn element_survives_outside(text: &str) -> bool {
    if text.len() != 1 {
        return true;
    }
    let b = text.as_bytes()[0];
    !REQUIRES_ESCAPE_OUTSIDE.contains(&b)
}

/// Only non-negated single-element classes of plain/escape elements flag.
pub(crate) fn collect_hits(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    class: &ClassScan,
    x_mode: bool,
    out: &mut Vec<(usize, usize, String, String)>,
) {
    let Some(elem) = single_plain_element(class) else {
        return;
    };
    let text = elem_text(bytes, content.clone(), elem);
    if x_mode && text.chars().any(char::is_whitespace) {
        return;
    }
    if !redundant(bytes, content.clone(), class, elem) {
        return;
    }
    let class_text = class_text(bytes, content.clone(), class);
    let element = escaped_hash_element(&class_text, &text);
    out.push((
        content.start + class.start,
        content.start + class.end,
        class_text,
        element,
    ));
}

fn single_plain_element(class: &ClassScan) -> Option<&Elem> {
    if class.negated || class.elements.len() != 1 {
        return None;
    }
    let elem = &class.elements[0];
    if matches!(elem.kind, ElemKind::Set | ElemKind::Posix) {
        return None;
    }
    Some(elem)
}

fn class_text(bytes: &[u8], content: std::ops::Range<usize>, class: &ClassScan) -> String {
    String::from_utf8_lossy(&bytes[content.start + class.start..content.start + class.end])
        .into_owned()
}

/// `[#]` must keep its escape outside a class: `\#`.
fn escaped_hash_element(class_text: &str, text: &str) -> String {
    if class_text == "[#]" {
        format!("\\{text}")
    } else {
        text.to_string()
    }
}
