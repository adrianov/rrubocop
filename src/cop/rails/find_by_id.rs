//! Rails/FindById — `find(id)` over `where(id:).take!` / `find_by!(id:)`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FindById;

const MSG: &str = "Use `find({id})` instead of `{bad}`.";

/// `id` pair → its value node (tree-sitter keeps the key without the colon).
fn id_pair_value<'a>(source: &'a SourceFile, pair: Node<'a>) -> Option<Node<'a>> {
    let key = pair.child_by_field_name("key")?;
    if node_bytes(source, key) != b"id" {
        return None;
    }
    pair.child_by_field_name("value")
}

/// Hash argument (or bare kwarg — tree-sitter keeps kwargs as direct pairs)
/// with exactly one `id:` pair → the pair's value node.
fn single_id_pair_value<'a>(source: &'a SourceFile, arg: Node<'a>) -> Option<Node<'a>> {
    match arg.kind() {
        "pair" => id_pair_value(source, arg),
        "hash" => {
            let mut cur = arg.walk();
            let pairs: Vec<Node<'_>> = arg
                .children(&mut cur)
                .filter(|c| c.kind() == "pair")
                .collect();
            if pairs.len() != 1 {
                return None;
            }
            id_pair_value(source, pairs[0])
        }
        _ => None,
    }
}

/// `User.where(id: id)` receiver with exactly one `id:` hash argument.
fn where_receiver_with_id<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let recv = call_receiver(node)?;
    if call_method_name(source, recv) != Some(b"where") {
        return None;
    }
    let args = argument_nodes(recv);
    if args.len() != 1 {
        return None;
    }
    single_id_pair_value(source, args[0]).map(|_| recv)
}

/// `take!` offense site via its `where(id: id)` receiver.
fn take_offense_site<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(usize, Node<'a>)> {
    let where_call = where_receiver_with_id(source, node)?;
    let where_selector = method_node(where_call)?;
    let id = single_id_pair_value(source, argument_nodes(where_call)[0])?;
    Some((where_selector.start_byte(), id))
}

/// `find_by_id!(id)` / `find_by!(id: id)` argument offense site.
fn bang_argument_site<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    resolve_id: impl Fn(&'a SourceFile, Node<'a>) -> Option<Node<'a>>,
) -> Option<(usize, Node<'a>)> {
    let args = argument_nodes(node);
    if args.len() != 1 {
        return None;
    }
    let id = resolve_id(source, args[0])?;
    let start = method_node(node)?.start_byte();
    Some((start, id))
}

/// `(edit start, id value)` pair for each recognized bang-method form.
fn offense_range_and_id<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(usize, Node<'a>)> {
    let method = call_method_name(source, node)?;
    if method == b"take!" {
        take_offense_site(source, node)
    } else if method == b"find_by_id!" {
        bang_argument_site(source, node, |_, arg| Some(arg))
    } else if method == b"find_by!" {
        bang_argument_site(source, node, single_id_pair_value)
    } else {
        None
    }
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let (range_start, id_value) = offense_range_and_id(source, node)?;
    let id = node_text_of(source, id_value);
    let bad = String::from_utf8_lossy(&source.as_bytes()[range_start..node.end_byte()]).into_owned();
    let msg = MSG.replace("{id}", &id).replace("{bad}", &bad);
    Some(
        Hit::new(range_start, node.end_byte(), msg)
            .edit(range_start, node.end_byte(), format!("find({id})")),
    )
}

fn node_text_of(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

impl Cop for FindById {
    fn name(&self) -> &'static str {
        "Rails/FindById"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"take!", b"find_by_id!", b"find_by!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FindById, "cops/rails/find_by_id");
}
