//! RSpecRails/MinitestAssertions — rewrite Minitest `assert_*` / `refute_*` to RSpec.

use tree_sitter::Node;

use crate::cop::rspec::helpers::RSPEC_INCLUDE;
use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, node_bytes, node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MinitestAssertions;

const NAMES: &[&[u8]] = &[
    b"assert_equal",
    b"assert_not_equal",
    b"refute_equal",
    b"assert_kind_of",
    b"assert_not_kind_of",
    b"refute_kind_of",
    b"assert_instance_of",
    b"assert_not_instance_of",
    b"refute_instance_of",
    b"assert_includes",
    b"assert_not_includes",
    b"refute_includes",
    b"assert_in_delta",
    b"assert_not_in_delta",
    b"refute_in_delta",
    b"assert_predicate",
    b"assert_not_predicate",
    b"refute_predicate",
    b"assert_match",
    b"refute_match",
    b"assert_nil",
    b"assert_not_nil",
    b"refute_nil",
    b"assert_empty",
    b"assert_not_empty",
    b"refute_empty",
    b"assert_true",
    b"assert_false",
    b"assert_response",
];

fn negated(method: &[u8]) -> bool {
    method.starts_with(b"assert_not_") || method.starts_with(b"refute_")
}

fn pred_name(source: &SourceFile, arg: Node<'_>) -> Option<String> {
    if !matches!(arg.kind(), "simple_symbol" | "symbol") {
        return None;
    }
    let raw = node_bytes(source, arg);
    let name = raw.strip_prefix(b":").unwrap_or(raw);
    let stem = name.strip_suffix(b"?")?;
    Some(format!("be_{}", std::str::from_utf8(stem).ok()?))
}

fn two_arg(
    source: &SourceFile,
    args: &[Node<'_>],
    swap: bool,
    assertion: impl FnOnce(String) -> String,
    msg_at: usize,
) -> Option<(String, String, Option<String>)> {
    if args.len() < 2 {
        return None;
    }
    let (actual, expected) = if swap {
        (args[0], args[1])
    } else {
        (args[1], args[0])
    };
    Some((
        node_text(source, actual),
        assertion(node_text(source, expected)),
        args.get(msg_at).map(|n| node_text(source, *n)),
    ))
}

fn one_arg(
    source: &SourceFile,
    args: &[Node<'_>],
    actual: Option<String>,
    assertion: String,
) -> Option<(String, String, Option<String>)> {
    let first = args.first()?;
    let actual = actual.unwrap_or_else(|| node_text(source, *first));
    Some((
        actual,
        assertion,
        args.get(1).map(|n| node_text(source, *n)),
    ))
}

fn parts<'a>(
    source: &SourceFile,
    node: Node<'a>,
    method: &[u8],
) -> Option<(String, String, Option<String>)> {
    let args = argument_nodes(node);
    pair_parts(source, method, &args)
        .or_else(|| unary_parts(source, method, &args))
}

fn pair_parts(
    source: &SourceFile,
    method: &[u8],
    args: &[Node<'_>],
) -> Option<(String, String, Option<String>)> {
    match method {
        b"assert_equal" | b"assert_not_equal" | b"refute_equal" => {
            two_arg(source, args, false, |e| format!("eq({e})"), 2)
        }
        b"assert_kind_of" | b"assert_not_kind_of" | b"refute_kind_of" => {
            two_arg(source, args, false, |e| format!("be_a_kind_of({e})"), 2)
        }
        b"assert_instance_of" | b"assert_not_instance_of" | b"refute_instance_of" => {
            two_arg(source, args, false, |e| format!("be_an_instance_of({e})"), 2)
        }
        b"assert_includes" | b"assert_not_includes" | b"refute_includes" => {
            two_arg(source, args, true, |e| format!("include({e})"), 2)
        }
        b"assert_match" | b"refute_match" => {
            two_arg(source, args, false, |e| format!("match({e})"), 2)
        }
        b"assert_in_delta" | b"assert_not_in_delta" | b"refute_in_delta" => delta_parts(source, args),
        b"assert_predicate" | b"assert_not_predicate" | b"refute_predicate" => {
            predicate_parts(source, args)
        }
        _ => None,
    }
}

fn unary_parts(
    source: &SourceFile,
    method: &[u8],
    args: &[Node<'_>],
) -> Option<(String, String, Option<String>)> {
    match method {
        b"assert_nil" | b"assert_not_nil" | b"refute_nil" => {
            one_arg(source, args, None, "eq(nil)".into())
        }
        b"assert_empty" | b"assert_not_empty" | b"refute_empty" => {
            one_arg(source, args, None, "be_empty".into())
        }
        b"assert_true" => one_arg(source, args, None, "be(true)".into()),
        b"assert_false" => one_arg(source, args, None, "be(false)".into()),
        b"assert_response" => one_arg(
            source,
            args,
            Some("response".into()),
            format!("have_http_status({})", node_text(source, *args.first()?)),
        ),
        _ => None,
    }
}

fn delta_parts(
    source: &SourceFile,
    args: &[Node<'_>],
) -> Option<(String, String, Option<String>)> {
    if args.len() < 2 {
        return None;
    }
    let delta = args
        .get(2)
        .map(|n| node_text(source, *n))
        .unwrap_or_else(|| "0.001".into());
    Some((
        node_text(source, args[1]),
        format!("be_within({delta}).of({})", node_text(source, args[0])),
        args.get(3).map(|n| node_text(source, *n)),
    ))
}

fn predicate_parts(
    source: &SourceFile,
    args: &[Node<'_>],
) -> Option<(String, String, Option<String>)> {
    if args.len() < 2 {
        return None;
    }
    Some((
        node_text(source, args[0]),
        pred_name(source, args[1])?,
        args.get(2).map(|n| node_text(source, *n)),
    ))
}

fn rewrite(source: &SourceFile, node: Node<'_>, method: &[u8]) -> Option<String> {
    let (actual, assertion, extra) = parts(source, node, method)?;
    let runner = if negated(method) { "not_to" } else { "to" };
    Some(match extra {
        Some(m) => format!("expect({actual}).{runner}({assertion}, {m})"),
        None => format!("expect({actual}).{runner} {assertion}"),
    })
}

impl Cop for MinitestAssertions {
    fn name(&self) -> &'static str {
        "RSpecRails/MinitestAssertions"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        RSPEC_INCLUDE
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_receiver(node).is_some() {
            return;
        }
        let Some(method) = call_method_name(source, node) else {
            return;
        };
        let Some(prefer) = rewrite(source, node, method) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(node.start_byte());
        let mut diag = self.diagnostic(source, line, col, format!("Use `{prefer}`."));
        if push_replace(
            &mut corrections,
            node.start_byte(),
            node.end_byte(),
            prefer,
            self.name(),
        ) {
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MinitestAssertions, "cops/rspec_rails/minitest_assertions");
}
