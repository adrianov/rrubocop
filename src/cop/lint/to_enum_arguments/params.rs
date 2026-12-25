//! Declared-parameter model for Lint/ToEnumArguments.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum DefArg {
    Arg,
    Restarg,
    Optarg,
    Kwarg,
    Kwrestarg,
    ForwardArg,
}

pub(super) struct DefParam {
    pub(super) kind: DefArg,
    pub(super) name: String,
    pub(super) source: String,
}

fn ident_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    node.child_by_field_name("name")
        .filter(|n| n.kind() == "identifier")
        .map(|n| node_text(source, n))
        .or_else(|| {
            let mut cur = node.walk();
            node.children(&mut cur)
                .find(|c| c.kind() == "identifier")
                .map(|n| node_text(source, n))
        })
}

pub(super) fn def_params(source: &SourceFile, def_node: Node<'_>) -> Vec<DefParam> {
    let Some(container) = def_node.child_by_field_name("parameters") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut cur = container.walk();
    for child in container.named_children(&mut cur) {
        if let Some(param) = def_param(source, child) {
            out.push(param);
        }
    }
    out
}

fn def_param(source: &SourceFile, child: Node<'_>) -> Option<DefParam> {
    let source_text = node_text(source, child);
    match child.kind() {
        "identifier" => Some(DefParam {
            kind: DefArg::Arg,
            name: source_text.clone(),
            source: source_text,
        }),
        "optional_parameter"
        | "keyword_parameter"
        | "splat_parameter"
        | "hash_splat_parameter"
        | "forward_parameter" => {
            let name = ident_name(source, child).unwrap_or_default();
            if name.is_empty() {
                return None;
            }
            Some(DefParam {
                kind: def_arg_kind(child.kind()),
                name,
                source: source_text,
            })
        }
        // block arguments are not checked
        _ => None,
    }
}

fn def_arg_kind(kind: &str) -> DefArg {
    match kind {
        "optional_parameter" => DefArg::Optarg,
        "keyword_parameter" => DefArg::Kwarg,
        "splat_parameter" => DefArg::Restarg,
        "hash_splat_parameter" => DefArg::Kwrestarg,
        _ => DefArg::ForwardArg,
    }
}
