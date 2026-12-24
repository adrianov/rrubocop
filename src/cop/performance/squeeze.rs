//! Performance/Squeeze — `squeeze` instead of `gsub(/a+/, 'a')`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta::{
    deterministic_regex, interpret_string_escapes, literal_regex_body, to_string_literal,
};
use super::util::{dot, emit_opt, plain_string, Hit};

pub struct Squeeze;

fn repeating_literal(body: &str) -> Option<String> {
    let lit = body.strip_suffix('+')?;
    deterministic_regex(lit).then(|| interpret_string_escapes(lit))
}

fn squeeze_unit(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let args = argument_nodes(node);
    let [re, repl] = args.as_slice() else {
        return None;
    };
    let unit = repeating_literal(&literal_regex_body(source, *re)?)?;
    let replace = plain_string(source, *repl)?;
    (replace == unit).then_some(replace)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let good = match call_method_name(source, node)? {
        b"gsub" => "squeeze",
        b"gsub!" => "squeeze!",
        _ => return None,
    };
    let recv = call_receiver(node)?;
    let replace = squeeze_unit(source, node)?;
    squeeze_hit(source, node, recv, good, &replace)
}

fn squeeze_hit(
    source: &SourceFile,
    node: Node<'_>,
    recv: Node<'_>,
    good: &str,
    replace: &str,
) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    let msg = format!("Use `{good}` instead of `{}`.", String::from_utf8_lossy(method));
    let sel = method_node(node)?;
    let replacement = format!(
        "{}{}{good}({})",
        node_text(source, recv),
        dot(source, node),
        to_string_literal(replace)
    );
    Some(Hit::new(sel.start_byte(), sel.end_byte(), msg).edit(
        node.start_byte(),
        node.end_byte(),
        replacement,
    ))
}

impl Cop for Squeeze {
    fn name(&self) -> &'static str {
        "Performance/Squeeze"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"gsub", b"gsub!"]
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
    crate::cop_fixture_tests!(Squeeze, "cops/performance/squeeze");
}
