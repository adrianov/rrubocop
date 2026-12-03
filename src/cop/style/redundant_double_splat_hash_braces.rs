//! Style/RedundantDoubleSplatHashBraces — `**{k: v}` → keyword args.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct RedundantDoubleSplatHashBraces;

const MSG: &str =
    "Remove the redundant double splat and braces, use keyword arguments directly.";

impl Cop for RedundantDoubleSplatHashBraces {
    fn name(&self) -> &'static str {
        "Style/RedundantDoubleSplatHashBraces"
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
        let Some(hash) = redundant_hash(source, node) else {
            return;
        };
        report(self, source, node, hash, diagnostics, &mut corrections);
    }
}

fn report(
    cop: &RedundantDoubleSplatHashBraces,
    source: &SourceFile,
    splat: Node<'_>,
    hash: Node<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(splat.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = splat.end_byte() - splat.start_byte();
    diag.corrected = maybe_autocorrect(cop, source, splat, hash, corrections);
    diagnostics.push(diag);
}

fn maybe_autocorrect(
    cop: &RedundantDoubleSplatHashBraces,
    source: &SourceFile,
    splat: Node<'_>,
    hash: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
) -> bool {
    if !splat.named_child(0).is_some_and(|c| c.id() == hash.id()) {
        return false;
    }
    push_replace(
        corrections,
        splat.start_byte(),
        splat.end_byte(),
        hash_pairs_source(source, hash),
        cop.name(),
    )
}

fn redundant_hash<'a>(source: &SourceFile, splat: Node<'a>) -> Option<Node<'a>> {
    let child = splat.named_child(0)?;
    match child.kind() {
        "hash" => keyword_hash(child).then_some(child),
        "call" if !allowed_non_hash_receiver(source, child) => {
            let root = root_receiver(child)?;
            keyword_hash(root).then_some(root)
        }
        _ => None,
    }
}

fn allowed_non_hash_receiver(source: &SourceFile, call: Node<'_>) -> bool {
    root_receiver(call).is_none_or(|root| root.kind() != "hash" || !mergeable_chain(source, call))
}

fn mergeable_chain(source: &SourceFile, mut call: Node<'_>) -> bool {
    loop {
        if !matches!(
            call_method_name(source, call),
            Some(b"merge") | Some(b"merge!")
        ) {
            return false;
        }
        match call.parent() {
            Some(p)
                if p.kind() == "call" && call_receiver(p).is_some_and(|r| r.id() == call.id()) =>
            {
                call = p;
            }
            _ => return true,
        }
    }
}

fn root_receiver(mut call: Node<'_>) -> Option<Node<'_>> {
    loop {
        let recv = call_receiver(call)?;
        if recv.kind() != "call" {
            return Some(recv);
        }
        call = recv;
    }
}

fn keyword_hash(hash: Node<'_>) -> bool {
    if hash.kind() != "hash" {
        return false;
    }
    let pairs: Vec<_> = hash
        .named_children(&mut hash.walk())
        .filter(|c| c.kind() == "pair")
        .collect();
    !pairs.is_empty() && pairs.iter().all(|p| !hash_rocket(*p))
}

fn hash_rocket(pair: Node<'_>) -> bool {
    pair.children(&mut pair.walk())
        .any(|c| !c.is_named() && c.kind() == "=>")
}

fn hash_pairs_source(source: &SourceFile, hash: Node<'_>) -> String {
    let full = String::from_utf8_lossy(node_bytes(source, hash));
    full.trim()
        .strip_prefix('{')
        .and_then(|s| s.strip_suffix('}'))
        .unwrap_or(&full)
        .trim()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        RedundantDoubleSplatHashBraces,
        "cops/style/redundant_double_splat_hash_braces"
    );
}
