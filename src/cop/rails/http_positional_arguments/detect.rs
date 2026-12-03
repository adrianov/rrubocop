//! Rails/HttpPositionalArguments — prefer keyword args for get/post/… in tests.

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, named_kids, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct HttpPositionalArguments;

const KEYWORDS: &[&str] = &[
    "method", "params", "session", "body", "flash", "xhr", "as", "headers", "env", "to",
];

fn rails_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 5.0) >= 5.0
}

fn pair_key(source: &SourceFile, pair: Node<'_>) -> Option<String> {
    let key = pair.child_by_field_name("key").or_else(|| pair.named_child(0))?;
    Some(node_text(source, key).trim_start_matches(':').to_string())
}

fn hash_is_keywordish(source: &SourceFile, hash: Node<'_>) -> bool {
    named_kids(hash)
        .into_iter()
        .filter(|p| p.kind() == "pair")
        .any(|p| pair_key(source, p).is_some_and(|k| KEYWORDS.contains(&k.as_str())))
        || named_kids(hash)
            .into_iter()
            .any(|n| matches!(n.kind(), "hash_splat_argument" | "hash_splat" | "forward_argument"))
}

fn http_verb(source: &SourceFile, node: Node<'_>) -> Option<&'static str> {
    let method = call_method_name(source, node)?;
    if call_receiver(node).is_some() {
        return None;
    }
    match method {
        b"get" => Some("get"),
        b"post" => Some("post"),
        b"put" => Some("put"),
        b"patch" => Some("patch"),
        b"delete" => Some("delete"),
        b"head" => Some("head"),
        _ => None,
    }
}

fn already_keyword(source: &SourceFile, second: Node<'_>) -> bool {
    (second.kind() == "hash" && hash_is_keywordish(source, second))
        || (second.kind() == "pair"
            && pair_key(source, second).is_some_and(|k| KEYWORDS.contains(&k.as_str())))
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if !rails_ok(config) {
        return None;
    }
    let verb = http_verb(source, node)?;
    let args = argument_nodes(node);
    if args.len() < 2 {
        return None;
    }
    let second = args[1];
    if already_keyword(source, second) {
        return None;
    }
    let mut hit = Hit::node(
        node,
        format!("Use keyword arguments instead of positional arguments for http call: `{verb}`."),
    );
    if matches!(second.kind(), "hash" | "pair") {
        hit = hit.edit(
            second.start_byte(),
            second.end_byte(),
            format!("params: {}", node_text(source, second)),
        );
    }
    Some(hit)
}

impl Cop for HttpPositionalArguments {
    fn name(&self) -> &'static str {
        "Rails/HttpPositionalArguments"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/test/**/*", "**/spec/**/*"]
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"get", b"post", b"put", b"patch", b"delete", b"head"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        HttpPositionalArguments,
        "cops/rails/http_positional_arguments"
    );
}
