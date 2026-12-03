mod cmp;
mod pred;

use tree_sitter::Node;

use crate::parse::source::SourceFile;
pub(super) use cmp::Hit;

pub(super) fn detect(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    match node.kind() {
        "binary" => cmp::detect_cmp(source, node),
        "call" | "command" | "command_call" => pred::detect_zero_pred(source, node),
        _ => None,
    }
}
