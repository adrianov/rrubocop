//! Map a parenthesized child to RuboCop's offense noun.

use tree_sitter::Node;

pub(super) fn message(begin: Node<'_>, inner: Node<'_>) -> Option<&'static str> {
    // `(+str).foo` / `(@x || {}).foo` — parens required as call receiver.
    if chained(begin) && matches!(inner.kind(), "unary" | "binary" | "or" | "and") {
        return None;
    }
    simple_kind(inner.kind())
        .or_else(|| assignment_msg(begin, inner))
        .or_else(|| binary_msg(begin, inner))
        .or_else(|| method_call_msg(begin, inner))
}

fn simple_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "identifier" | "instance_variable" | "class_variable" | "global_variable" => {
            Some("a variable")
        }
        "true" | "false" | "nil" | "integer" | "float" | "complex" | "rational" | "string"
        | "heredoc_beginning" | "simple_symbol" | "hash_key_symbol" | "array" | "hash"
        | "regex" | "character" => Some("a literal"),
        // RuboCop only flags special keywords (`self`, `super`, …), not `(if …; end)`.
        "self" => Some("a keyword"),
        "constant" | "scope_resolution" => Some("a constant"),
        "parenthesized_statements" | "unary" | "element_reference" => Some("a method call"),
        _ => None,
    }
}

fn assignment_msg(begin: Node<'_>, inner: Node<'_>) -> Option<&'static str> {
    if !matches!(inner.kind(), "assignment" | "operator_assignment") {
        return None;
    }
    begin
        .parent()
        .is_none_or(|p| {
            matches!(
                p.kind(),
                "program" | "begin" | "body_statement" | "then" | "else"
            )
        })
        .then_some("an assignment")
}

fn binary_msg(begin: Node<'_>, inner: Node<'_>) -> Option<&'static str> {
    if inner.kind() != "binary" {
        return None;
    }
    if is_comparison(inner) {
        return begin.parent().is_none().then_some("a comparison expression");
    }
    is_logical(inner).then(|| logical_msg(begin)).flatten()
}

fn is_comparison(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur).any(|c| {
        !c.is_named()
            && matches!(
                c.kind(),
                "==" | "!=" | "<" | ">" | "<=" | ">=" | "<=>" | "===" | "=~" | "!~"
            )
    })
}

fn is_logical(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|c| !c.is_named() && matches!(c.kind(), "&&" | "||" | "and" | "or"))
}

fn logical_msg(begin: Node<'_>) -> Option<&'static str> {
    // Chained receivers (`(@x || {}).m`) are filtered in `message`.
    let parent = begin.parent()?;
    if matches!(
        parent.kind(),
        "binary" | "or" | "and" | "argument_list" | "pair" | "if" | "if_modifier"
    ) {
        return None;
    }
    Some("a logical expression")
}

fn method_call_msg(begin: Node<'_>, inner: Node<'_>) -> Option<&'static str> {
    if !matches!(inner.kind(), "call" | "command" | "command_call") {
        return None;
    }
    let has_args = has_named_args(inner);
    let parenthesized = args_parenthesized(inner);
    if chained(begin) && has_args && !parenthesized {
        return None;
    }
    (!has_args || parenthesized || singular_parent(begin)).then_some("a method call")
}

fn has_named_args(inner: Node<'_>) -> bool {
    inner.child_by_field_name("arguments").is_some_and(|a| {
        let mut cur = a.walk();
        a.named_children(&mut cur).next().is_some()
    })
}

fn args_parenthesized(inner: Node<'_>) -> bool {
    inner.child_by_field_name("arguments").is_some_and(|a| {
        let mut cur = a.walk();
        a.children(&mut cur).next().is_some_and(|c| c.kind() == "(")
    })
}

fn singular_parent(begin: Node<'_>) -> bool {
    begin
        .parent()
        .is_none_or(|p| crate::cop::shared::named_kids(p).len() <= 1)
}

fn chained(begin: Node<'_>) -> bool {
    begin.parent().is_some_and(|p| match p.kind() {
        "call" => p
            .child_by_field_name("receiver")
            .is_some_and(|r| r.id() == begin.id()),
        // `(a || {})[k]` — parens required as index receiver.
        "element_reference" => p
            .child_by_field_name("object")
            .or_else(|| {
                let mut cur = p.walk();
                p.named_children(&mut cur).next()
            })
            .is_some_and(|r| r.id() == begin.id()),
        _ => false,
    })
}
