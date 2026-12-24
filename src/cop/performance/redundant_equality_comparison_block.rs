//! Performance/RedundantEqualityComparisonBlock — `all?(x)` instead of `all? { |i| i == x }`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids, node_bytes, node_text,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{block_of, emit_opt, sole_stmt, Hit};

pub struct RedundantEqualityComparisonBlock;

fn one_param<'a>(source: &'a SourceFile, block: Node<'a>) -> Option<&'a [u8]> {
    let params = block.child_by_field_name("parameters")?;
    match named_kids(params).as_slice() {
        [p] if p.kind() == "identifier" => Some(node_bytes(source, *p)),
        _ => None,
    }
}

fn cmp_method(method: &[u8], allow_regexp: bool) -> bool {
    matches!(method, b"==" | b"===" | b"is_a?" | b"kind_of?")
        || (!allow_regexp && matches!(method, b"=~" | b"match?"))
}

fn comparison<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    allow_regexp: bool,
) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
    if body.kind() == "binary" {
        return binary_cmp(source, body, allow_regexp);
    }
    call_cmp(source, body, allow_regexp)
}

fn binary_cmp<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    allow_regexp: bool,
) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
    let method = node_bytes(source, body.child_by_field_name("operator")?);
    cmp_method(method, allow_regexp).then_some(())?;
    Some((
        method,
        body.child_by_field_name("left")?,
        body.child_by_field_name("right")?,
    ))
}

fn call_cmp<'a>(
    source: &'a SourceFile,
    body: Node<'a>,
    allow_regexp: bool,
) -> Option<(&'a [u8], Node<'a>, Node<'a>)> {
    let method = call_method_name(source, body)?;
    cmp_method(method, allow_regexp).then_some(())?;
    let args = argument_nodes(body);
    let [arg] = args.as_slice() else {
        return None;
    };
    Some((method, call_receiver(body)?, *arg))
}

fn ident_is(source: &SourceFile, node: Node<'_>, name: &[u8]) -> bool {
    node.kind() == "identifier" && node_bytes(source, node) == name
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if config.get_f64("TargetRubyVersion", 2.7) < 2.5 {
        return None;
    }
    let method = call_method_name(source, node)?;
    matches!(method, b"all?" | b"any?" | b"one?" | b"none?").then_some(())?;
    let block = block_of(node)?;
    let new_arg = replacement_arg(source, block, config)?;
    equality_hit(node, method, block, &new_arg)
}

fn replacement_arg(source: &SourceFile, block: Node<'_>, config: &CopConfig) -> Option<String> {
    let param = one_param(source, block)?;
    let body = sole_stmt(block)?;
    let (cmp, left, right) = comparison(source, body, config.get_bool("AllowRegexpMatch", true))?;
    other_side(source, cmp, left, right, param)
}

fn other_side(
    source: &SourceFile,
    cmp: &[u8],
    left: Node<'_>,
    right: Node<'_>,
    param: &[u8],
) -> Option<String> {
    if matches!(cmp, b"is_a?" | b"kind_of?") && ident_is(source, right, param) {
        return None;
    }
    if cmp == b"===" {
        return ident_is(source, right, param).then(|| node_text(source, left));
    }
    swapped_arg(source, left, right, param)
}

fn swapped_arg(source: &SourceFile, left: Node<'_>, right: Node<'_>, param: &[u8]) -> Option<String> {
    if ident_is(source, left, param) {
        Some(node_text(source, right))
    } else if ident_is(source, right, param) {
        Some(node_text(source, left))
    } else {
        None
    }
}

fn equality_hit(
    node: Node<'_>,
    method: &[u8],
    block: Node<'_>,
    new_arg: &str,
) -> Option<Hit> {
    let start = method_node(node)?.start_byte();
    let prefer = format!("{}({new_arg})", String::from_utf8_lossy(method));
    Some(
        Hit::new(start, block.end_byte(), format!("Use `{prefer}` instead of block."))
            .edit(start, block.end_byte(), prefer),
    )
}

impl Cop for RedundantEqualityComparisonBlock {
    fn name(&self) -> &'static str {
        "Performance/RedundantEqualityComparisonBlock"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"all?", b"any?", b"one?", b"none?"]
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
        RedundantEqualityComparisonBlock,
        "cops/performance/redundant_equality_comparison_block"
    );
}
