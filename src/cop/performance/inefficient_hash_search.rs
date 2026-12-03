//! Performance/InefficientHashSearch — `key?` / `value?` instead of `keys.include?`.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{Hit, dot, emit_opt, is_call};

pub struct InefficientHashSearch;

fn preferred(method: &[u8], long: bool) -> Option<&'static str> {
    match (method, long) {
        (b"keys", false) => Some("key?"),
        (b"keys", true) => Some("has_key?"),
        (b"values", false) => Some("value?"),
        (b"values", true) => Some("has_value?"),
        _ => None,
    }
}

/// `(argument, inner call, its method)` of `hash.keys.include?(arg)`.
fn search_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, Node<'a>, &'a [u8])> {
    let [arg] = argument_nodes(node)[..] else {
        return None;
    };
    let inner = call_receiver(node).filter(|r| is_call(*r) && argument_nodes(*r).is_empty())?;
    Some((arg, inner, call_method_name(source, inner)?))
}

fn offense(source: &SourceFile, node: Node<'_>, long: bool) -> Option<Hit> {
    let (arg, inner, method) = search_parts(source, node)?;
    let good = preferred(method, long)?;
    let msg = format!("Use `#{good}` instead of `#{}.include?`.", String::from_utf8_lossy(method));
    let hash = node_text(source, call_receiver(inner)?);
    let fixed = format!("{hash}{}{good}({})", dot(source, inner), node_text(source, arg));
    Some(Hit::node(node, msg).edit(node.start_byte(), node.end_byte(), fixed))
}

impl Cop for InefficientHashSearch {
    fn name(&self) -> &'static str {
        "Performance/InefficientHashSearch"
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
        &[b"include?"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let long = config.get_str("PreferredHashMethodsEnforcedStyle", "short") == "long";
        emit_opt(self, source, offense(source, node, long), diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(InefficientHashSearch, "cops/performance/inefficient_hash_search");
}
