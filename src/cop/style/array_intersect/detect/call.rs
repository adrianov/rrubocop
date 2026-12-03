use tree_sitter::Node;

use super::{mk_hit, pred, straight, Hit};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::pair;

pub(super) fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if node.child_by_field_name("block").is_some() {
        return None;
    }
    let method = call_method_name(source, node)?;
    if method == b"positive?" || method == b"zero?" {
        return size_hit(source, node, method == b"positive?");
    }
    if !pred(method, config) {
        return None;
    }
    let (l, r) = pair::pair(source, call_receiver(node)?)?;
    mk_hit(source, node, l, r, straight(method))
}

fn size_hit(source: &SourceFile, node: Node<'_>, positive: bool) -> Option<Hit> {
    let inner = call_receiver(node)?;
    if !pair::size_on_intersection(source, inner) {
        return None;
    }
    let (l, r) = pair::pair(source, call_receiver(inner)?)?;
    mk_hit(source, node, l, r, positive)
}