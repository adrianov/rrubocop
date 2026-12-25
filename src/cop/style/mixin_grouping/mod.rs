//! Style/MixinGrouping — `include`/`extend`/`prepend` argument grouping.

use tree_sitter::Node;

mod corrections;

use corrections::{group_into, highlight_len, removal_range, separate};
use crate::cop::shared::{call_method_name, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MixinGrouping;

const MIXIN_METHODS: &[&[u8]] = &[b"include", b"extend", b"prepend"];

const MSG: &str = "Put `{mixin}` mixins in {suffix}.";

/// Bare `include A, B` calls at the top level of a class/module body.
fn body_mixins<'a>(source: &SourceFile, class: Node<'a>) -> Vec<Node<'a>> {
    let mut out = Vec::new();
    let Some(body) = class.child_by_field_name("body") else {
        return out;
    };
    let mut cur = body.walk();
    for child in body.children(&mut cur) {
        if !matches!(child.kind(), "call" | "command" | "command_call") {
            continue;
        }
        let Some(m) = call_method_name(source, child) else {
            continue;
        };
        if MIXIN_METHODS.contains(&m) && !args_of(child).is_empty() {
            out.push(child);
        }
    }
    out
}

fn args_of(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "argument_list")
        .map(|list| {
            let mut cur = list.walk();
            list.named_children(&mut cur).collect()
        })
        .unwrap_or_default()
}

fn siblings_same_method<'a>(source: &SourceFile, node: Node<'a>, body: Node<'a>) -> Vec<Node<'a>> {
    let method = call_method_name(source, node);
    body_mixins(source, body)
        .into_iter()
        .filter(|m| call_method_name(source, *m) == method)
        .collect()
}

fn body_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("body")
}

/// Pending offense: (start, end, message, edits).
type Pending = Vec<(usize, usize, String, Vec<(usize, usize, String)>)>;


impl Cop for MixinGrouping {
    fn name(&self) -> &'static str {
        "Style/MixinGrouping"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class", "module"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        let grouped = config.get_str("EnforcedStyle", "separated") == "grouped";
        let mut pending: Pending = Vec::new();
        for mixin in body_mixins(source, node) {
            if grouped {
                check_grouped(source, node, mixin, &mut pending);
            } else {
                push_separated(source, mixin, &mut pending);
            }
        }
        flush(self, source, pending, diagnostics, corrections);
    }
}

/// Separated mode: multi-arg mixin becomes one offense with per-line edits.
fn push_separated(source: &SourceFile, mixin: Node<'_>, pending: &mut Pending) {
    if args_of(mixin).len() <= 1 {
        return;
    }
    let Some(method) = call_method_name(source, mixin) else {
        return;
    };
    let method = String::from_utf8_lossy(method).into_owned();
    let msg = MSG.replace("{mixin}", &method).replace("{suffix}", "separate statements");
    let edit = (mixin.start_byte(), mixin.end_byte(), separate(source, mixin));
    pending.push((mixin.start_byte(), mixin.end_byte(), msg, vec![edit]));
}

fn check_grouped(source: &SourceFile, class: Node<'_>, mixin: Node<'_>, pending: &mut Pending) {
    if body_of(class).is_none() {
        return;
    }
    let members = siblings_same_method(source, mixin, class);
    if members.len() <= 1 {
        return;
    }
    let Some(method) = call_method_name(source, mixin) else {
        return;
    };
    let method = String::from_utf8_lossy(method).into_owned();
    let msg = MSG.replace("{mixin}", &method).replace("{suffix}", "a single statement");
    let edits = grouped_edits(source, mixin, &members);
    pending.push((mixin.start_byte(), mixin.end_byte(), msg, edits));
}

/// First member absorbs the group; later members are deleted outright.
fn grouped_edits(source: &SourceFile, mixin: Node<'_>, members: &[Node<'_>]) -> Vec<(usize, usize, String)> {
    if members.first().map(|m| m.id()) == Some(mixin.id()) {
        let text = group_into(source, mixin, members);
        return vec![(mixin.start_byte(), mixin.end_byte(), text)];
    }
    match prev_member(members, mixin) {
        Some(p) => {
            let (start, end) = removal_range(source, mixin, p.end_byte());
            vec![(start, end, String::new())]
        }
        None => Vec::new(),
    }
}

/// Closest member before the mixin, if any.
fn prev_member<'a>(members: &[Node<'a>], mixin: Node<'_>) -> Option<Node<'a>> {
    members
        .iter()
        .take_while(|m| m.start_byte() < mixin.start_byte())
        .last()
        .copied()
}

fn flush(
    cop: &dyn Cop,
    source: &SourceFile,
    pending: Pending,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    for (start, end, msg, edits) in pending {
        flush_one(cop, source, start, end, msg, &edits, &mut corrections, diagnostics);
    }
}

fn flush_one(
    cop: &dyn Cop,
    source: &SourceFile,
    start: usize,
    end: usize,
    msg: String,
    edits: &[(usize, usize, String)],
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, col, msg);
    diag.correctable = !edits.is_empty();
    diag.highlight_length = highlight_len(source, start, end);
    for (s, e, t) in edits {
        push_replace(corrections, *s, *e, t.clone(), cop.name());
    }
    diag.corrected = diag.correctable;
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MixinGrouping, "cops/style/mixin_grouping");

    #[test]
    fn grouped_enforced_style() {
        let config = CopConfig {
            options: std::iter::once((
                "EnforcedStyle".to_string(),
                serde_yml::Value::String("grouped".into()),
            ))
            .collect(),
            ..CopConfig::default()
        };
        crate::testutil::assert_cop_offenses_full_with_config(
            &MixinGrouping,
            b"class Foo\n  include Bar\n  ^^^^^^^^^^^ Style/MixinGrouping: Put `include` mixins in a single statement.\n  include Baz\n  ^^^^^^^^^^^ Style/MixinGrouping: Put `include` mixins in a single statement.\nend\n",
            config,
        );
    }
}
