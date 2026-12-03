use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn offense(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<(&'static str, String)> {
    if config.get_str("EnforcedStyle", "return") == "return_nil" {
        bare_return(node).then(|| ("Use `return nil` instead of `return`.", "return nil".into()))
    } else {
        return_nil_node(source, node)
            .then(|| ("Use `return` instead of `return nil`.", "return".into()))
    }
}

fn return_args(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    let named: Vec<_> = node.named_children(&mut cur).collect();
    if let Some(first) = named.first() {
        if first.kind() == "argument_list" {
            let mut c2 = first.walk();
            return first.named_children(&mut c2).collect();
        }
    }
    named
}

fn is_nil(source: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "nil" || node_bytes(source, node) == b"nil"
}

fn return_nil_node(source: &SourceFile, node: Node<'_>) -> bool {
    let args = return_args(node);
    args.len() == 1 && is_nil(source, args[0])
}

fn bare_return(node: Node<'_>) -> bool {
    return_args(node).is_empty()
}
