//! Performance/RedundantStringChars — avoid `chars` before index/size/empty?.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, index_args, Hit};

pub struct RedundantStringChars;

fn chars_call(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"chars") && argument_nodes(node).is_empty()
}

fn args_src(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| node_text(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

fn good_and_bad(source: &SourceFile, method: &[u8], args: &[Node<'_>]) -> Option<(String, String)> {
    let bad = match method {
        b"[]" => format!("chars[{}]", args_src(source, args)),
        _ if args.is_empty() => format!("chars.{}", String::from_utf8_lossy(method)),
        _ => format!(
            "chars.{}({})",
            String::from_utf8_lossy(method),
            args_src(source, args)
        ),
    };
    let good = match method {
        b"slice" => format!("[{}].chars", args_src(source, args)),
        b"[]" | b"first" => good_index(source, method, args)?,
        b"last" if args.is_empty() => "[-1]".into(),
        b"take" => format!("[0...{}].chars", node_text(source, *args.first()?)),
        b"length" | b"size" | b"empty?" => format!(".{}", String::from_utf8_lossy(method)),
        _ => return None,
    };
    Some((good, bad))
}

fn good_index(source: &SourceFile, method: &[u8], args: &[Node<'_>]) -> Option<String> {
    let first = args.first().copied();
    if first.is_some_and(|a| a.kind() == "range") {
        return Some(format!("[{}].chars", args_src(source, args)));
    }
    if method == b"first" && !args.is_empty() {
        return Some(format!("[0...{}].chars", node_text(source, first?)));
    }
    Some(match first {
        Some(a) => format!("[{}]", node_text(source, a)),
        None => "[0]".into(),
    })
}

fn chars_parts<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Option<(Node<'a>, &'a [u8], Vec<Node<'a>>, usize)> {
    if node.kind() == "element_reference" {
        let chars = node.child_by_field_name("object")?;
        return Some((chars, b"[]", index_args(node), node.end_byte()));
    }
    Some((
        call_receiver(node)?,
        call_method_name(source, node)?,
        argument_nodes(node),
        node.end_byte(),
    ))
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let (chars, method, args, end) = chars_parts(source, node)?;
    chars_call(source, chars).then_some(())?;
    call_receiver(chars)?;
    (method != b"last" || args.is_empty()).then_some(())?;
    chars_hit(source, chars, method, &args, end)
}

fn chars_hit(
    source: &SourceFile,
    chars: Node<'_>,
    method: &[u8],
    args: &[Node<'_>],
    end: usize,
) -> Option<Hit> {
    let (good, bad) = good_and_bad(source, method, args)?;
    let start = method_node(chars)?.start_byte();
    let corr_start = chars
        .child_by_field_name("operator")
        .map(|d| d.start_byte())
        .unwrap_or(start);
    Some(Hit::new(start, end, format!("Use `{good}` instead of `{bad}`.")).edit(corr_start, end, good))
}

impl Cop for RedundantStringChars {
    fn name(&self) -> &'static str {
        "Performance/RedundantStringChars"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "element_reference"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[
            b"slice", b"first", b"last", b"take", b"length", b"size", b"empty?",
        ]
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
        RedundantStringChars,
        "cops/performance/redundant_string_chars"
    );
}
