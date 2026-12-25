//! Rails/ActionOrder — enforce consistent ordering of RESTful controller actions.

use tree_sitter::Node;

use super::util::{Hit, emit};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod visibility;

use visibility::{is_visibility_word, visibility_of};

pub struct ActionOrder;

const MSG: &str = "Action `{current}` should appear before `{previous}`.";

const DEFAULT_ORDER: &[&str] = &["index", "show", "new", "edit", "create", "update", "destroy"];

fn expected_order(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("ExpectedOrder")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| DEFAULT_ORDER.iter().map(|s| s.to_string()).collect())
}

fn def_name<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a [u8]> {
    if node.kind() != "method" {
        return None;
    }
    let name = node.child_by_field_name("name")?;
    Some(node_bytes(source, name))
}

/// All `def` nodes in the class subtree, in document order.
fn collect_defs<'a>(node: Node<'a>, out: &mut Vec<Node<'a>>) {
    if node.kind() == "method" {
        out.push(node);
    }
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        collect_defs(child, out);
    }
}

fn comment_only_line(source: &SourceFile, line: usize) -> bool {
    source
        .line_text(line)
        .is_some_and(|t| matches!(t.trim_start().chars().next(), Some('#')))
}

fn line_end(source: &SourceFile, line: usize) -> usize {
    source
        .line_start(line + 1)
        .unwrap_or_else(|| source.as_bytes().len())
}

/// Byte range covering preceding full-line comments through the node's line.
fn range_with_comments_and_lines(source: &SourceFile, node: Node<'_>) -> (usize, usize) {
    let (mut start_line, _) = source.offset_to_line_col(node.start_byte());
    let (end_line, _) =
        source.offset_to_line_col(node.end_byte().saturating_sub(1).max(node.start_byte()));
    while start_line > 1 && comment_only_line(source, start_line - 1) {
        start_line -= 1;
    }
    (
        source.line_start(start_line).unwrap_or(node.start_byte()),
        line_end(source, end_line),
    )
}

fn hit_with_move(
    source: &SourceFile,
    current: Node<'_>,
    previous: Node<'_>,
    msg: String,
) -> Hit {
    let hit = Hit::node(current, msg);
    let current_target = wrapping_statement(current);
    let previous_target = wrapping_statement(previous);
    let (ps, pe) = range_with_comments_and_lines(source, previous_target);
    let (cs, ce) = range_with_comments_and_lines(source, current_target);
    if cs < pe {
        return hit;
    }
    let bytes = source.as_bytes();
    let curr = String::from_utf8_lossy(&bytes[cs..ce]).into_owned();
    hit.edit(ps, ps, curr).edit(cs, ce, "")
}

/// RuboCop `correction_target`: a def wrapped in an `if` moves the whole `if`.
fn wrapping_statement(def: Node<'_>) -> Node<'_> {
    let mut cur = def;
    while let Some(parent) = cur.parent() {
        match parent.kind() {
            "if" | "elsif" | "unless" => return parent,
            "class" | "module" => return cur,
            _ => {}
        }
        cur = parent;
    }
    cur
}

/// Tracked method defs in the class whose names appear in `order`.
fn ordered_defs<'a>(
    source: &'a SourceFile,
    class_node: Node<'a>,
    order: &[String],
) -> Vec<Node<'a>> {
    let mut defs = Vec::new();
    collect_defs(class_node, &mut defs);
    defs.into_iter()
        .filter(|d| {
            def_name(source, *d)
                .map(|name| {
                    let text = String::from_utf8_lossy(name);
                    order.iter().any(|o| o == &text)
                })
                .unwrap_or(false)
        })
        .collect()
}

/// Position of a def's name in `order`; unknown names sort first.
fn order_position(source: &SourceFile, def: Node<'_>, order: &[String]) -> usize {
    def_name(source, def)
        .and_then(|n| {
            let text = String::from_utf8_lossy(n);
            order.iter().position(|o| o == &text)
        })
        .unwrap_or(0)
}

/// Out-of-order hit for `current` appearing before `previous`.
fn out_of_order_hit(source: &SourceFile, current: Node<'_>, previous: Node<'_>) -> Hit {
    let current_name = String::from_utf8_lossy(def_name(source, current).unwrap_or(b""));
    let previous_name = String::from_utf8_lossy(def_name(source, previous).unwrap_or(b""));
    let msg = MSG
        .replace("{current}", &current_name)
        .replace("{previous}", &previous_name);
    hit_with_move(source, current, previous, msg)
}

fn check_class(
    cop: &ActionOrder,
    source: &SourceFile,
    class_node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let order = expected_order(config);
    for pair in ordered_defs(source, class_node, &order).windows(2) {
        let (previous, current) = (pair[0], pair[1]);
        if visibility_of(source, current) != b"public" {
            continue;
        }
        if order_position(source, current, &order) >= order_position(source, previous, &order) {
            continue;
        }
        emit(
            cop,
            source,
            out_of_order_hit(source, current, previous),
            diagnostics,
            corrections,
        );
    }
}

impl Cop for ActionOrder {
    fn name(&self) -> &'static str {
        "Rails/ActionOrder"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/controllers/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_class(
            self,
            source,
            node,
            config,
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(ActionOrder, "cops/rails/action_order");

    #[test]
    fn custom_expected_order_option() {
        let config = CopConfig {
            options: std::iter::once((
                "ExpectedOrder".to_string(),
                serde_yml::Value::Sequence(vec![
                    serde_yml::Value::String("destroy".into()),
                    serde_yml::Value::String("index".into()),
                ]),
            ))
            .collect(),
            ..CopConfig::default()
        };
        crate::testutil::assert_cop_offenses_full_with_config(
            &ActionOrder,
            b"class C < ApplicationController\n  def index; end\n  def destroy; end\n  ^^^^^^^^^^^^^^^^^ Rails/ActionOrder: Action `destroy` should appear before `index`.\nend\n",
            config,
        );
    }
}
