//! Performance/RedundantSplitRegexpArgument — `split(',')` instead of `split(/,/)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta::{deterministic_regex, literal_regex_body, regex_flags};
use super::util::{emit_opt, Hit};

pub struct RedundantSplitRegexpArgument;

const KEEP_ESCAPE: &[&str] = &["\\n", "\\\"", "\\'", "\\\\", "\\t", "\\b", "\\f", "\\r"];

fn replacement(body: &str) -> String {
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(next) = chars.next() {
                let esc = format!("\\{next}");
                if KEEP_ESCAPE.contains(&esc.as_str()) {
                    out.push_str(&esc);
                } else {
                    out.push(next);
                }
            }
        } else {
            out.push(ch);
        }
    }
    format!("\"{}\"", out.replace('"', "\\\""))
}

fn split_regex<'a>(source: &SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    (call_method_name(source, node) == Some(b"split")).then_some(())?;
    call_receiver(node)?;
    let args = argument_nodes(node);
    let [re] = args.as_slice() else {
        return None;
    };
    split_body(source, *re).map(|body| (*re, body))
}

fn split_body(source: &SourceFile, re: Node<'_>) -> Option<String> {
    (re.kind() == "regex").then_some(())?;
    (!regex_flags(node_bytes(source, re)).contains(&b'i')).then_some(())?;
    let body = literal_regex_body(source, re)?;
    (body != " " && deterministic_regex(&body)).then_some(body)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (re, body) = split_regex(source, node)?;
    Some(
        Hit::node(re, "Use string as argument instead of regexp.".into()).edit(
            re.start_byte(),
            re.end_byte(),
            replacement(&body),
        ),
    )
}

impl Cop for RedundantSplitRegexpArgument {
    fn name(&self) -> &'static str {
        "Performance/RedundantSplitRegexpArgument"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"split"]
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
    crate::cop_fixture_tests!(
        RedundantSplitRegexpArgument,
        "cops/performance/redundant_split_regexp_argument"
    );
}
