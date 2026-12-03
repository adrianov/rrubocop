mod reader;
mod writer;

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn in_class_like(node: Node<'_>) -> bool {
    let mut cur = node;
    while let Some(p) = cur.parent() {
        match p.kind() {
            "class" | "singleton_class" => return true,
            "module" => return false,
            _ => cur = p,
        }
    }
    false
}

pub(super) fn accessor_kind(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<&'static str> {
    if reader::trivial_reader(source, node, config) {
        Some("reader")
    } else if writer::trivial_writer(source, node, config) {
        Some("writer")
    } else {
        None
    }
}
