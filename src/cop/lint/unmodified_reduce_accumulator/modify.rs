use super::*;

/// Pattern 1: `method(el, …)` — 2+ args incl. the element.
/// Pattern 2: `el.method(…)` on a VALUE_KINDS argument (not `&.`),
/// incl. binary `el == acc`.
pub(super) fn call_element_modified(source: &SourceFile, node: Node<'_>, elem: &str) -> bool {
    let method = call_method_name(source, node);
    if method != Some(b"[]") && method != Some(b"[]=") {
        let args = args_of(node);
        if args.len() >= 2 && args.iter().any(|a| bare_identifier(source, *a, elem)) {
            return true;
        }
    }
    call_receiver_element_modified(source, node, elem)
}

pub(super) fn call_receiver_element_modified(source: &SourceFile, node: Node<'_>, elem: &str) -> bool {
    let Some(receiver) = node.child_by_field_name("receiver") else {
        return false;
    };
    if call_safe_navigation(node) || !bare_identifier(source, receiver, elem) {
        return false;
    }
    args_of(node)
        .iter()
        .any(|a| VALUE_KINDS.contains(&a.kind()))
}

pub(super) fn binary_element_modified(source: &SourceFile, node: Node<'_>, elem: &str) -> bool {
    let Some(left) = node.child_by_field_name("left") else {
        return false;
    };
    let Some(right) = node.child_by_field_name("right") else {
        return false;
    };
    bare_identifier(source, left, elem) && VALUE_KINDS.contains(&right.kind())
}

pub(super) fn element_modified(source: &SourceFile, node: Node<'_>, elem: &str) -> bool {
    match node.kind() {
        "call" | "command" | "command_call" => call_element_modified(source, node, elem),
        "binary" => binary_element_modified(source, node, elem),
        "assignment" | "operator_assignment" => node
            .child_by_field_name("left")
            .is_some_and(|left| bare_identifier(source, left, elem)),
        _ => false,
    }
}

pub(super) fn message(method: &str, accum: &str) -> String {
    format!("Ensure the accumulator `{accum}` will be modified by `{method}`.")
}

pub(super) fn message_index(method: &str) -> String {
    format!("Do not return an element of the accumulator in `{method}`.")
}

/// First return value of the shape `acc[k]` (index not using `elem`) or
/// `acc[k] = …`.
pub(super) fn index_return_of_root<'a>(
    source: &'a SourceFile,
    root: Node<'a>,
    accum: &str,
    elem: &str,
    method: &str,
) -> Option<(Node<'a>, String)> {
    match root.kind() {
        "element_reference" => element_index_return(source, root, accum, elem, method),
        "assignment" => assignment_index_return(source, root, accum, method),
        _ => None,
    }
}

pub(super) fn element_index_return<'a>(
    source: &'a SourceFile,
    root: Node<'a>,
    accum: &str,
    elem: &str,
    method: &str,
) -> Option<(Node<'a>, String)> {
    let object = root.child_by_field_name("object");
    let args = index_args(root);
    let object_is_accum = object.is_some_and(|o| bare_identifier(source, o, accum));
    let single_index = args.len() == 1;
    let index_uses_elem = single_index && lvar_used(source, args[0], elem);
    (object_is_accum && single_index && !index_uses_elem)
        .then(|| (root, message_index(method)))
}

pub(super) fn assignment_index_return<'a>(
    source: &'a SourceFile,
    root: Node<'a>,
    accum: &str,
    method: &str,
) -> Option<(Node<'a>, String)> {
    let left_is_elem_index = root
        .child_by_field_name("left")
        .filter(|l| l.kind() == "element_reference")
        .and_then(|l| l.child_by_field_name("object"))
        .is_some_and(|o| bare_identifier(source, o, accum));
    left_is_elem_index.then(|| (root, message_index(method)))
}

pub(super) fn accumulator_index_return<'a>(
    source: &'a SourceFile,
    values: &[Node<'a>],
    accum: &str,
    elem: &str,
    method: &str,
) -> Option<(Node<'a>, String)> {
    values
        .iter()
        .flat_map(|value| scan_roots(*value))
        .find_map(|root| index_return_of_root(source, root, accum, elem, method))
}
