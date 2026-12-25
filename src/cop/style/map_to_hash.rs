//! Style/MapToHash — pass a block to `to_h` instead of `map.to_h`.

use tree_sitter::Node;

use crate::cop::shared::{
    argument_nodes, call_method_name, call_receiver, method_node, named_kids, node_bytes,
    node_text, push_replace,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MapToHash;

fn block_of<'a>(node: Node<'a>) -> Option<Node<'a>> {
    node.children(&mut node.walk())
        .find(|c| matches!(c.kind(), "block" | "do_block"))
}

const MSG: &str = "Pass a block to `to_h` instead of calling `{method}{dot}to_h`.";

struct Hit<'a> {
    map_call: Node<'a>,
    map_selector: Node<'a>,
    to_h: Node<'a>,
    method: &'a [u8],
    dot: String,
}

/// `x.map { … }.to_h` or `x.map(&:sym).to_h` (csend forms included).
fn detect<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit<'a>> {
    if call_method_name(source, node)? != b"to_h" {
        return None;
    }
    let map_call = call_receiver(node)?;
    let method = call_method_name(source, map_call)?;
    if !matches!(method, b"map" | b"collect") {
        return None;
    }
    if !has_map_block(map_call) {
        return None;
    }
    Some(Hit {
        map_call,
        map_selector: method_node(map_call)?,
        to_h: node,
        method,
        dot: map_dot(map_call),
    })
}

/// The map call carries a block, or a block pass with contents.
fn has_map_block(map_call: Node<'_>) -> bool {
    let has_block = block_of(map_call).is_some();
    let block_pass = matches!(argument_nodes(map_call).as_slice(), [a]
        if a.kind() == "block_argument" && !named_kids(*a).is_empty());
    has_block || block_pass
}

/// The interpolated dot is the MAP call's operator (`map&.to_h` for csend).
fn map_dot(map_call: Node<'_>) -> String {
    if crate::cop::shared::call_safe_navigation(map_call) {
        "&.".to_string()
    } else {
        ".".to_string()
    }
}

/// Remove `.to_h`; rewrite the map selector; unwrap `|(k, v)|` destructuring.
fn correction_edits(
    source: &SourceFile,
    hit: &Hit<'_>,
) -> Option<Vec<(usize, usize, String)>> {
    // `to_h` already carrying its own block is left alone (offense only).
    if block_of(hit.to_h).is_some() {
        return Some(Vec::new());
    }
    let mut edits = Vec::new();
    drop_to_h_suffix(hit, &mut edits)?;
    rewrite_selector(hit, &mut edits);
    unwrap_destructuring(source, hit, &mut edits);
    Some(edits)
}

/// Delete the `.to_h` dot plus selector.
fn drop_to_h_suffix(hit: &Hit<'_>, edits: &mut Vec<(usize, usize, String)>) -> Option<()> {
    let to_h_sel = method_node(hit.to_h)?;
    if let Some(dot) = hit
        .to_h
        .children(&mut hit.to_h.walk())
        .find(|c| !c.is_named() && matches!(c.kind(), "." | "&."))
    {
        edits.push((dot.start_byte(), to_h_sel.end_byte(), String::new()));
    }
    Some(())
}

/// Map selector becomes `to_h`.
fn rewrite_selector(hit: &Hit<'_>, edits: &mut Vec<(usize, usize, String)>) {
    edits.push((
        hit.map_selector.start_byte(),
        hit.map_selector.end_byte(),
        "to_h".into(),
    ));
}

/// `|(k, v)|` → `(k, v)` when the map block destructures.
fn unwrap_destructuring(source: &SourceFile, hit: &Hit<'_>, edits: &mut Vec<(usize, usize, String)>) {
    if let Some(destructured) = destructured_parameter(hit.map_call) {
        let text = node_text(source, destructured);
        edits.push((
            destructured.start_byte(),
            destructured.end_byte(),
            text[1..text.len() - 1].to_string(),
        ));
    }
}

/// `|(k, v)|` parameter of the map block, when destructured.
fn destructured_parameter<'a>(map_call: Node<'a>) -> Option<Node<'a>> {
    block_of(map_call)
        .and_then(|b| b.child_by_field_name("parameters"))
        .and_then(|params| {
            named_kids(params)
                .into_iter()
                .find(|c| c.kind() == "destructured_parameter")
        })
}

impl Cop for MapToHash {
    fn name(&self) -> &'static str {
        "Style/MapToHash"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"to_h"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 2.6 {
            return;
        }
        let Some(hit) = detect(source, node) else {
            return;
        };
        report(self, source, &hit, corrections, diagnostics);
    }
}

/// Diagnostic + `.map { … }` → `to_h { … }` edits for a confirmed hit.
fn report(
    cop: &MapToHash,
    source: &SourceFile,
    hit: &Hit<'_>,
    mut corrections: Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(hit.map_selector.start_byte());
    let mut diag = cop.diagnostic(source, line, col, hit_message(hit));
    diag.highlight_length = node_bytes(source, hit.map_selector).len();
    let edits = correction_edits(source, hit).unwrap_or_default();
    diag.correctable = !edits.is_empty();
    for (s, e, t) in edits {
        push_replace(&mut corrections, s, e, t, cop.name());
    }
    diag.corrected = diag.correctable;
    diagnostics.push(diag);
}

/// `Pass a block to `to_h` instead of calling `map.to_h`.` for the hit.
fn hit_message(hit: &Hit<'_>) -> String {
    MSG
        .replace("{method}", &String::from_utf8_lossy(&hit.method))
        .replace("{dot}", &hit.dot)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MapToHash, "cops/style/map_to_hash");

    #[test]
    fn disabled_before_ruby_26() {
        let config = CopConfig {
            options: std::iter::once((
                "TargetRubyVersion".to_string(),
                serde_yml::Value::from(2.5),
            ))
            .collect(),
            ..CopConfig::default()
        };
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &MapToHash,
            b"something.map { |x| [x, x.to_s] }.to_h\n",
            config,
        );
    }
}
