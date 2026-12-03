//! Style/TrivialAccessors — prefer `attr_reader` / `attr_writer`.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct TrivialAccessors;

const DEFAULT_ALLOWED: &[&[u8]] = &[
    b"to_ary", b"to_a", b"to_c", b"to_enum", b"to_h", b"to_hash", b"to_i", b"to_int", b"to_io",
    b"to_open", b"to_path", b"to_proc", b"to_r", b"to_regexp", b"to_str", b"to_s", b"to_sym",
    b"initialize",
];

fn method_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    node.child_by_field_name("name")
        .map(|n| node_bytes(source, n))
}

fn unwrap_body(body: Node<'_>) -> Node<'_> {
    match body.kind() {
        "begin" | "body_statement" | "block_body" => {
            let mut cur = body.walk();
            let kids: Vec<_> = body.named_children(&mut cur).collect();
            if kids.len() == 1 {
                kids[0]
            } else {
                body
            }
        }
        _ => body,
    }
}

fn has_params(node: Node<'_>) -> bool {
    node.child_by_field_name("parameters")
        .is_some_and(|p| p.named_child(0).is_some())
}

fn allowed_name(name: &[u8], config: &CopConfig) -> bool {
    DEFAULT_ALLOWED.contains(&name)
        || config.options.get("AllowedMethods").is_some_and(|v| {
            v.as_sequence().is_some_and(|seq| {
                seq.iter()
                    .any(|x| x.as_str().is_some_and(|s| s.as_bytes() == name))
            })
        })
}

fn names_match(source: &SourceFile, name: &[u8], ivar: Node<'_>) -> bool {
    let raw = node_bytes(source, ivar);
    raw.starts_with(b"@")
        && name
            .strip_suffix(b"=")
            .or_else(|| name.strip_suffix(b"?"))
            .unwrap_or(name)
            == &raw[1..]
}

fn blocked_scope(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        match p.kind() {
            "class" | "singleton_class" => return false,
            "module" => return true,
            "block" | "do_block"
                if p.parent().is_some_and(|c| {
                    matches!(c.kind(), "call" | "command" | "command_call")
                        && call_method_name(source, c) == Some(b"instance_eval")
                }) =>
            {
                return true;
            }
            "program" => return false,
            _ => {}
        }
        cur = p.parent();
    }
    false
}

fn trivial_reader<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<Node<'a>> {
    if has_params(node) {
        return None;
    }
    let name = method_name(source, node)?;
    if allowed_name(name, config)
        || (config.get_bool("AllowPredicates", true) && name.ends_with(b"?"))
    {
        return None;
    }
    let body = unwrap_body(node.child_by_field_name("body")?);
    if body.kind() != "instance_variable" {
        return None;
    }
    if config.get_bool("ExactNameMatch", true) && !names_match(source, name, body) {
        return None;
    }
    node.child_by_field_name("name")
}

fn single_param_matches(source: &SourceFile, node: Node<'_>, right: Node<'_>) -> bool {
    let Some(params) = node.child_by_field_name("parameters") else {
        return false;
    };
    let mut cur = params.walk();
    let ids: Vec<_> = params
        .named_children(&mut cur)
        .filter(|c| c.kind() == "identifier")
        .collect();
    ids.len() == 1 && node_bytes(source, ids[0]) == node_bytes(source, right)
}

fn writer_assign<'a>(body: Node<'a>) -> Option<(Node<'a>, Node<'a>)> {
    if body.kind() != "assignment" {
        return None;
    }
    let left = body.child_by_field_name("left")?;
    let right = body.child_by_field_name("right")?;
    (left.kind() == "instance_variable" && right.kind() == "identifier").then_some((left, right))
}

fn trivial_writer(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let Some(name) = method_name(source, node) else {
        return false;
    };
    if (!name.ends_with(b"=") && config.get_bool("AllowDSLWriters", true)) || allowed_name(name, config)
    {
        return false;
    }
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    let Some((left, right)) = writer_assign(unwrap_body(body)) else {
        return false;
    };
    (!config.get_bool("ExactNameMatch", true) || names_match(source, name, left))
        && single_param_matches(source, node, right)
}

fn kind_and_name<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(&'static str, Node<'a>)> {
    if let Some(name) = trivial_reader(source, node, config) {
        return Some(("reader", name));
    }
    if trivial_writer(source, node, config) {
        return Some(("writer", node.child_by_field_name("name")?));
    }
    None
}

impl Cop for TrivialAccessors {
    fn name(&self) -> &'static str {
        "Style/TrivialAccessors"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["method", "singleton_method"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if node.parent().is_none()
            || blocked_scope(source, node)
            || (config.get_bool("IgnoreClassMethods", false) && node.kind() == "singleton_method")
        {
            return;
        }
        let Some((kind, name_node)) = kind_and_name(source, node, config) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(name_node.start_byte());
        diagnostics.push(self.diagnostic(
            source,
            line,
            col,
            format!("Use `attr_{kind}` to define trivial {kind} methods."),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(TrivialAccessors, "cops/style/trivial_accessors");
}
