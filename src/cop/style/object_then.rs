//! Style/ObjectThen — consistent `Object#then` / `Object#yield_self` naming.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct ObjectThen;

fn block_call<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let parent = node.parent()?;
    call_method_name(source, parent).map(|_| parent)
}

fn is_block_pass_call(node: Node<'_>) -> bool {
    let args = argument_nodes(node);
    args.len() == 1 && args[0].kind() == "block_argument"
}

fn replaces_selector(node: Node<'_>, style: &str) -> String {
    if style == "then" && call_receiver(node).is_none() {
        "self.then".to_string()
    } else {
        style.to_string()
    }
}

fn current_name<'a>(source: &'a SourceFile, node: Node<'_>) -> &'a [u8] {
    call_method_name(source, node).unwrap_or(b"")
}

fn report(
    cop: &ObjectThen,
    source: &SourceFile,
    node: Node<'_>,
    selector: Node<'_>,
    style: &str,
    current: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = format!("Prefer `{style}` over `{current}`.");
    let (line, col) = source.offset_to_line_col(selector.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    if let Some(corr) = corrections.as_deref_mut() {
        corr.push(Correction {
            start: selector.start_byte(),
            end: selector.end_byte(),
            replacement: replaces_selector(node, style),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn check_method_node(
    cop: &ObjectThen,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let style = config.get_str("EnforcedStyle", "then");
    let current = current_name(source, node);
    if current == style.as_bytes() {
        return;
    }
    let Some(selector) = method_node(node) else {
        return;
    };
    let current = String::from_utf8_lossy(current).into_owned();
    report(
        cop,
        source,
        node,
        selector,
        style,
        &current,
        diagnostics,
        corrections,
    );
}

impl Cop for ObjectThen {
    fn name(&self) -> &'static str {
        "Style/ObjectThen"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block", "call", "csend"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"then", b"yield_self"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if config.get_f64("TargetRubyVersion", 2.7) < 2.6 {
            return;
        }
        match node.kind() {
            "block" | "do_block" => {
                let Some(call) = block_call(source, node) else {
                    return;
                };
                let name = call_method_name(source, call).unwrap_or(b"");
                if !matches!(name, b"then" | b"yield_self") {
                    return;
                }
                check_method_node(self, source, call, config, diagnostics, &mut corrections);
            }
            _ => {
                if !is_block_pass_call(node) {
                    return;
                }
                check_method_node(self, source, node, config, diagnostics, &mut corrections);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ObjectThen, "cops/style/object_then");
    fn cfg(key: &str, value: serde_yml::Value) -> CopConfig {
        let mut c = CopConfig::default();
        c.options.insert(key.into(), value);
        c
    }

    #[test]
    fn yield_self_style_flags_then() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &ObjectThen,
            b"obj.then { |x| x }\n    ^^^^ Style/ObjectThen: Prefer `yield_self` over `then`.\n",
            cfg("EnforcedStyle", "yield_self".into()),
        );
    }
}
