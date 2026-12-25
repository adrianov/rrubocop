//! `…Controller` class name → Rails controller path
//! (`Admin::WidgetsController` → `admin/widgets`).

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

pub(super) fn class_name_text<'a>(source: &'a SourceFile, class: Node<'a>) -> Option<&'a str> {
    let name = class.child_by_field_name("name")?;
    std::str::from_utf8(node_bytes(source, name)).ok()
}

pub(super) fn module_chain<'a>(source: &'a SourceFile, class: Node<'a>) -> Vec<&'a str> {
    let mut chain = Vec::new();
    let mut cur = class.parent();
    while let Some(node) = cur {
        if node.kind() == "module" {
            if let Some(name) = node.child_by_field_name("name") {
                if let Ok(text) = std::str::from_utf8(node_bytes(source, name)) {
                    chain.push(text);
                }
            }
        }
        cur = node.parent();
    }
    chain.reverse();
    chain
}

/// Does an uppercase char at `i` need a `_` before it?
fn needs_underscore(chars: &[char], i: usize) -> bool {
    if i == 0 {
        return false;
    }
    let prev = chars[i - 1];
    let prev_lower_or_digit = prev.is_ascii_lowercase() || prev.is_ascii_digit();
    let prev_upper_next_lower = prev
        .is_ascii_uppercase()
        && chars.get(i + 1).is_some_and(|n| n.is_ascii_lowercase());
    prev_lower_or_digit || prev_upper_next_lower
}

/// Lowercase rendering of an uppercase char at `i`, with `_` separator.
fn push_upper(out: &mut String, chars: &[char], i: usize, c: char) {
    if needs_underscore(chars, i) {
        out.push('_');
    }
    out.push(c.to_ascii_lowercase());
}

/// ActiveSupport `String#underscore` (the subset needed for controller paths).
fn underscore(input: &str) -> String {
    let s = input.replace("::", "/");
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 4);
    for (i, &c) in chars.iter().enumerate() {
        if c == '-' {
            out.push('_');
        } else if c.is_ascii_uppercase() {
            push_upper(&mut out, &chars, i, c);
        } else {
            out.push(c);
        }
    }
    out
}

/// `Admin::WidgetsController` → `"admin/widgets"`.
pub(super) fn controller_path<'a>(source: &'a SourceFile, class: Node<'a>) -> Option<String> {
    let class_name = class_name_text(source, class)?;
    let mut full = module_chain(source, class).join("::");
    if full.is_empty() {
        full = class_name.to_string();
    } else {
        full.push_str("::");
        full.push_str(class_name);
    }
    let stripped = full.strip_suffix("Controller").unwrap_or(&full);
    Some(underscore(stripped))
}
