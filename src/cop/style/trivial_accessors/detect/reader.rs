use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::writer::{method_name, names_match, unwrap_body};

pub(super) fn trivial_reader(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "method" || node.child_by_field_name("parameters").is_some() {
        return false;
    }
    let Some(name) = method_name(source, node) else {
        return false;
    };
    if config.get_bool("AllowPredicates", true) && name.ends_with(b"?") {
        return false;
    }
    let Some(body) = node.child_by_field_name("body") else {
        return false;
    };
    let stmt = unwrap_body(body);
    stmt.kind() == "instance_variable"
        && (!config.get_bool("ExactNameMatch", true)
            || names_match(name, node_bytes(source, stmt)))
}
