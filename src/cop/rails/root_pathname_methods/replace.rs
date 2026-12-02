//! Build Pathname-style replacements for Rails/RootPathnameMethods.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, node_text};
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

use super::detect::{is_dir_glob, rails_root_pathname};

fn join_parenthesized(source: &SourceFile, path: Node<'_>) -> bool {
    path.child_by_field_name("arguments")
        .is_none_or(|a| source.as_bytes().get(a.start_byte()) == Some(&b'('))
}

fn path_source(source: &SourceFile, path: Node<'_>) -> String {
    let raw = node_text(source, path);
    if call_method_name(source, path) != Some(b"join") || join_parenthesized(source, path) {
        return raw;
    }
    // `Rails.root.join 'a', 'b'` → `Rails.root.join('a', 'b')`
    if let Some(space) = raw.find(' ') {
        let mut out = raw;
        out.replace_range(space..=space, "(");
        out.push(')');
        return out;
    }
    raw
}

fn arg_source(source: &SourceFile, arg: Node<'_>) -> String {
    let text = node_text(source, arg);
    if arg.kind() == "array" {
        format!("*{text}")
    } else {
        text
    }
}

fn build_path_replacement(
    source: &SourceFile,
    path: Node<'_>,
    method: &[u8],
    args: &[Node<'_>],
) -> String {
    let mut out = format!(
        "{}.{}",
        path_source(source, path),
        String::from_utf8_lossy(method)
    );
    if args.is_empty() {
        return out;
    }
    let joined = args
        .iter()
        .map(|a| arg_source(source, *a))
        .collect::<Vec<_>>()
        .join(", ");
    out.push('(');
    out.push_str(&joined);
    out.push(')');
    out
}

fn string_lit_inner(source: &SourceFile, node: Node<'_>) -> Option<String> {
    if !matches!(node.kind(), "string" | "raw_string") {
        return None;
    }
    let b = node_bytes(source, node);
    let inner = b
        .strip_prefix(b"'")
        .or_else(|| b.strip_prefix(b"\""))
        .unwrap_or(b);
    let inner = inner
        .strip_suffix(b"'")
        .or_else(|| inner.strip_suffix(b"\""))
        .unwrap_or(inner);
    Some(String::from_utf8_lossy(inner).into_owned())
}

fn join_glob_arg(source: &SourceFile, path: Node<'_>, double_quotes: bool) -> String {
    let args = argument_nodes(path);
    if args.len() == 1 {
        return node_text(source, args[0]);
    }
    let mut interpolation = false;
    let mut parts = Vec::new();
    for arg in &args {
        if let Some(s) = string_lit_inner(source, *arg) {
            parts.push(s);
        } else {
            interpolation = true;
            parts.push(format!("#{{{}}}", node_text(source, *arg)));
        }
    }
    let body = parts.join("/");
    let q = if double_quotes || interpolation {
        '"'
    } else {
        '\''
    };
    format!("{q}{body}{q}")
}

fn build_glob_replacement(source: &SourceFile, path: Node<'_>, double_quotes: bool) -> String {
    let recv = node_text(source, rails_root_pathname(source, path).unwrap_or(path));
    let arg = if call_method_name(source, path) == Some(b"join") {
        join_glob_arg(source, path, double_quotes)
    } else if double_quotes {
        "\"\"".to_string()
    } else {
        "''".to_string()
    };
    format!("{recv}.glob({arg})")
}

pub(super) fn replacement_for(
    source: &SourceFile,
    node: Node<'_>,
    path: Node<'_>,
    method: &[u8],
    args: &[Node<'_>],
    config: &CopConfig,
) -> String {
    if is_dir_glob(source, node) {
        let dq = config.get_str("StringLiteralsEnforcedStyle", "single_quotes") == "double_quotes";
        build_glob_replacement(source, path, dq)
    } else {
        build_path_replacement(source, path, method, args)
    }
}
