//! Symbolic / numeric status autocorrect hits.

use tree_sitter::Node;

use crate::cop::rails::util::Hit;
use crate::cop::shared::{node_bytes, node_text};
use crate::parse::source::SourceFile;

const NUM_TO_SYM: &[(i64, &str)] = &[
    (200, "ok"),
    (201, "created"),
    (204, "no_content"),
    (301, "moved_permanently"),
    (302, "found"),
    (304, "not_modified"),
    (400, "bad_request"),
    (401, "unauthorized"),
    (403, "forbidden"),
    (404, "not_found"),
    (422, "unprocessable_entity"),
    (500, "internal_server_error"),
];

fn sym_for(n: i64) -> Option<&'static str> {
    NUM_TO_SYM.iter().find(|(k, _)| *k == n).map(|(_, s)| *s)
}

fn num_for(s: &str) -> Option<i64> {
    NUM_TO_SYM
        .iter()
        .find(|(_, name)| *name == s)
        .map(|(n, _)| *n)
}

fn parse_int(source: &SourceFile, status: Node<'_>) -> Option<i64> {
    std::str::from_utf8(node_bytes(source, status))
        .ok()?
        .parse()
        .ok()
}

pub(super) fn symbolic_hit(source: &SourceFile, status: Node<'_>) -> Option<Hit> {
    if status.kind() != "integer" {
        return None;
    }
    let n = parse_int(source, status)?;
    let prefer = format!(":{}", sym_for(n)?);
    Some(
        Hit::node(
            status,
            format!("Prefer `{prefer}` over `{n}` to define HTTP status code."),
        )
        .edit(status.start_byte(), status.end_byte(), prefer),
    )
}

pub(super) fn numeric_hit(source: &SourceFile, status: Node<'_>) -> Option<Hit> {
    if !matches!(status.kind(), "simple_symbol") {
        return None;
    }
    let name = node_text(source, status)
        .trim_start_matches(':')
        .to_string();
    if matches!(name.as_str(), "error" | "success" | "missing" | "redirect") {
        return None;
    }
    let n = num_for(&name)?;
    let current = format!(":{name}");
    Some(
        Hit::node(
            status,
            format!("Prefer `{n}` over `{current}` to define HTTP status code."),
        )
        .edit(status.start_byte(), status.end_byte(), n.to_string()),
    )
}
