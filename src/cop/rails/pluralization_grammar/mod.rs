//! Rails/PluralizationGrammar — singular/plural ActiveSupport duration methods.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver, method_node, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct PluralizationGrammar;

const SINGULAR_TO_PLURAL: &[(&[u8], &str)] = &[
    (b"second", "seconds"),
    (b"minute", "minutes"),
    (b"hour", "hours"),
    (b"day", "days"),
    (b"week", "weeks"),
    (b"fortnight", "fortnights"),
    (b"month", "months"),
    (b"year", "years"),
    (b"byte", "bytes"),
    (b"kilobyte", "kilobytes"),
    (b"megabyte", "megabytes"),
    (b"gigabyte", "gigabytes"),
    (b"terabyte", "terabytes"),
    (b"petabyte", "petabytes"),
    (b"exabyte", "exabytes"),
    (b"zettabyte", "zettabytes"),
];

fn plural_of(method: &[u8]) -> Option<&str> {
    SINGULAR_TO_PLURAL
        .iter()
        .find(|(s, _)| *s == method)
        .map(|(_, p)| *p)
}

fn singular_of(method: &[u8]) -> Option<&str> {
    SINGULAR_TO_PLURAL
        .iter()
        .find(|(_, p)| p.as_bytes() == method)
        .map(|(s, _)| std::str::from_utf8(s).unwrap_or(""))
}

fn literal_number(source: &SourceFile, node: Node<'_>) -> Option<f64> {
    match node.kind() {
        "integer" | "float" => std::str::from_utf8(node_bytes(source, node))
            .ok()
            .and_then(|s| s.parse().ok()),
        _ => None,
    }
}

fn correct_method(method: &[u8], singular_recv: bool) -> Option<&str> {
    if singular_recv {
        singular_of(method)
    } else {
        plural_of(method)
    }
}

fn is_offense(method: &[u8], number: f64) -> bool {
    let singular_recv = number.abs() == 1.0;
    let is_plural_method = method.ends_with(b"s");
    (singular_recv && is_plural_method) || (!singular_recv && !is_plural_method)
}

fn known_duration(method: &[u8]) -> bool {
    plural_of(method).is_some() || singular_of(method).is_some()
}

fn build_hit(source: &SourceFile, node: Node<'_>, recv: Node<'_>, correct: &str) -> Hit {
    let num_text = std::str::from_utf8(node_bytes(source, recv)).unwrap_or("?");
    let meth = method_node(node).unwrap_or(node);
    Hit::node(node, format!("Prefer `{num_text}.{correct}`.")).edit(
        meth.start_byte(),
        meth.end_byte(),
        correct,
    )
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    if !known_duration(method) {
        return None;
    }
    let recv = call_receiver(node)?;
    let number = literal_number(source, recv)?;
    if !is_offense(method, number) {
        return None;
    }
    let correct = correct_method(method, number.abs() == 1.0)?;
    Some(build_hit(source, node, recv, correct))
}

impl Cop for PluralizationGrammar {
    fn name(&self) -> &'static str {
        "Rails/PluralizationGrammar"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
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
    crate::cop_fixture_tests!(PluralizationGrammar, "cops/rails/pluralization_grammar");
}
