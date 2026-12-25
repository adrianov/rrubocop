use super::*;

/// Names of the first two block parameters (accumulator, element). A
/// destructured element has no single name — represented as `""`.
pub(super) fn first_identifier_name(source: &SourceFile, node: Node<'_>) -> String {
    let mut inner = node.walk();
    node.children(&mut inner)
        .find(|c| c.kind() == "identifier")
        .map(|c| node_text(source, c).to_string())
        .unwrap_or_default()
}

pub(super) fn param_binding_name(source: &SourceFile, child: Node<'_>) -> String {
    match child.kind() {
        "identifier" | "optional_parameter" => node_text(source, child).to_string(),
        // `(el, index)`: the element keeps the name of its first binding.
        "splat_parameter" | "destructured_parameter" => first_identifier_name(source, child),
        _ => String::new(),
    }
}

fn counts_as_param(params: Node<'_>, idx: usize, child: Node<'_>) -> bool {
    child.is_named() && params.field_name_for_child(idx as u32) != Some("locals")
}

pub(super) fn param_names(source: &SourceFile, params: Node<'_>) -> (Option<String>, Option<String>) {
    let mut names = Vec::new();
    let mut cur = params.walk();
    for (idx, child) in params.children(&mut cur).enumerate() {
        if counts_as_param(params, idx, child) {
            names.push(param_binding_name(source, child));
        }
    }
    param_pair(names)
}

fn param_pair(names: Vec<String>) -> (Option<String>, Option<String>) {
    let elem = names.get(1).cloned().filter(|s| !s.is_empty());
    (names.into_iter().next(), elem)
}

/// numblock parameters: accumulator `_1`, element `_2` (arity from body `_N`).
pub(super) fn anonymous_params(source: &SourceFile, node: Node<'_>) -> (Option<String>, Option<String>) {
    let Some(body) = block_body(node) else {
        return (None, None);
    };
    let mut max = 0;
    scan_numbered(source, body, &mut max);
    if max >= 2 {
        (Some("_1".to_string()), Some("_2".to_string()))
    } else {
        (None, None)
    }
}

pub(super) fn numbered_arity(source: &SourceFile, node: Node<'_>) -> Option<usize> {
    if node.kind() != "identifier" {
        return None;
    }
    let name = node_bytes(source, node);
    if name.len() < 2 || name[0] != b'_' || !name[1..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(&name[1..])
        .ok()
        .and_then(|digits| digits.parse::<usize>().ok())
}

pub(super) fn scan_numbered(source: &SourceFile, node: Node<'_>, max: &mut usize) {
    if is_block(node) && node.child_by_field_name("parameters").is_some() {
        return;
    }
    if let Some(n) = numbered_arity(source, node) {
        *max = (*max).max(n);
        return;
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        scan_numbered(source, child, max);
    }
}
