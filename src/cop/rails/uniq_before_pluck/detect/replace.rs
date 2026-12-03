//! Autocorrect edits for UniqBeforePluck.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::parse::source::SourceFile;

type Edit = (usize, usize, String);

fn pluck_dot<'a>(source: &SourceFile, pluck: Node<'a>) -> Option<Node<'a>> {
    let mut cur = pluck.walk();
    pluck.children(&mut cur).find(|c| {
        let b = node_bytes(source, *c);
        *b == *b"." || *b == *b"&."
    })
}

pub(super) fn distinct_edits(
    source: &SourceFile,
    pluck: Node<'_>,
    uniq_meth: Node<'_>,
) -> (Edit, Edit) {
    let remove = (
        pluck.end_byte(),
        uniq_meth.end_byte(),
        String::new(),
    );
    let insert = if let Some(dot) = pluck_dot(source, pluck) {
        (dot.start_byte(), dot.start_byte(), ".distinct".to_string())
    } else {
        (
            pluck.start_byte(),
            pluck.start_byte(),
            "distinct.".to_string(),
        )
    };
    (remove, insert)
}
