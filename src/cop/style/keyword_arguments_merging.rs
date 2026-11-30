//! Style/KeywordArgumentsMerging — prefer `**opts, foo: 1` over `**opts.merge(foo: 1)`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct KeywordArgumentsMerging;

impl Cop for KeywordArgumentsMerging {
    fn name(&self) -> &'static str {
        "Style/KeywordArgumentsMerging"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["hash_splat_argument"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((merge, recv, args)) = merge_kwargs(source, node) else {
            return;
        };
        report(self, source, node, merge, recv, &args, diagnostics, &mut corrections);
    }
}

fn merge_kwargs<'a>(
    source: &SourceFile,
    splat: Node<'a>,
) -> Option<(Node<'a>, Node<'a>, Vec<Node<'a>>)> {
    let child = splat.named_child(0)?;
    if child.kind() != "call" || call_method_name(source, child) != Some(b"merge") {
        return None;
    }
    let args = argument_nodes(child);
    if args.iter().any(|a| a.kind() == "block_argument") {
        return None;
    }
    Some((child, child.child_by_field_name("receiver")?, args))
}

fn report(
    cop: &KeywordArgumentsMerging,
    source: &SourceFile,
    splat: Node<'_>,
    merge: Node<'_>,
    recv: Node<'_>,
    args: &[Node<'_>],
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(merge.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        col,
        "Provide additional arguments directly rather than using `merge`.".into(),
    );
    diag.highlight_length = merge.end_byte() - merge.start_byte();
    let replacement = format!("**{}, {}", text(source, recv), format_args(source, args));
    diag.corrected = push_replace(
        corrections,
        splat.start_byte(),
        splat.end_byte(),
        replacement,
        cop.name(),
    );
    diagnostics.push(diag);
}

fn text(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(node_bytes(source, node)).into_owned()
}

fn format_args(source: &SourceFile, args: &[Node<'_>]) -> String {
    args.iter()
        .map(|a| format_arg(source, *a))
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_arg(source: &SourceFile, arg: Node<'_>) -> String {
    match arg.kind() {
        "hash" => strip_braces(source, arg),
        "pair" | "hash_splat_argument" => text(source, arg),
        _ => format!("**{}", text(source, arg)),
    }
}

fn strip_braces(source: &SourceFile, hash: Node<'_>) -> String {
    let t = text(source, hash);
    t.strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&t)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::correction::CorrectionSet;
    use crate::cop::walker::BatchedWalker;

    crate::cop_fixture_tests!(
        KeywordArgumentsMerging,
        "cops/style/keyword_arguments_merging"
    );

    fn collect_corrs(src: &str) -> Vec<Correction> {
        let source = SourceFile::from_bytes("t.rb", src.into());
        let tree = crate::parse::parse_ruby(&source).expect("parse");
        let mut corrs = Vec::new();
        BatchedWalker::new(vec![&KeywordArgumentsMerging], vec![&CopConfig::default()]).walk(
            &source,
            tree.root_node(),
            &mut Vec::new(),
            Some(&mut corrs),
        );
        corrs
    }

    fn corrected(src: &str) -> String {
        String::from_utf8_lossy(&CorrectionSet::from_vec(collect_corrs(src)).apply(src.as_bytes()))
            .into_owned()
    }

    #[test]
    fn autocorrect_matches_rubocop() {
        assert_eq!(
            corrected("foo(x, **options.merge(y: 1))\n"),
            "foo(x, **options, y: 1)\n"
        );
        assert_eq!(
            corrected("foo(x, **options.merge(other_options))\n"),
            "foo(x, **options, **other_options)\n"
        );
        assert_eq!(
            corrected("foo(x, **options.merge({ y: 1 }))\n"),
            "foo(x, **options,  y: 1 )\n"
        );
    }
}
