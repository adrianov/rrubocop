//! Style/MapIntoArray — `each` with `<<`/`push`/`append` replaced by `map`.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use shape::{each_call, line_range, push_stmt, return_value_used, suitable_arg, trailing_read};

mod dest;
mod initializer;
mod shape;

pub struct MapIntoArray;

const MSG: &str = "Use `map` instead of `each` to map elements into an array.";

fn correction(
    source: &SourceFile,
    each: Node<'_>,
    push: Node<'_>,
    arg: Node<'_>,
    dest_name: &[u8],
    target: dest::Target<'_>,
) -> Vec<(usize, usize, String)> {
    if return_value_used(each) {
        return Vec::new();
    }
    let mut edits = Vec::new();
    selector_to_map(each, &mut edits);
    match target {
        dest::Target::Tap(tap_block) => tap_edits(source, tap_block, each, &mut edits),
        dest::Target::Assignment(asgn) => assignment_edits(source, asgn, each, dest_name, &mut edits),
    }
    edits.push((push.start_byte(), arg.start_byte(), String::new()));
    edits.push((arg.end_byte(), push.end_byte(), String::new()));
    edits
}

/// `each` selector becomes `map`.
fn selector_to_map(each: Node<'_>, edits: &mut Vec<(usize, usize, String)>) {
    if let Some(sel) = crate::cop::shared::method_node(each) {
        edits.push((sel.start_byte(), sel.end_byte(), "map".to_string()));
    }
}

/// Hoist `dest = ` before the each; drop the tap block's closing `}`/`end`.
fn tap_edits(
    source: &SourceFile,
    tap_block: Node<'_>,
    each: Node<'_>,
    edits: &mut Vec<(usize, usize, String)>,
) {
    if let Some(param) = dest::tap_param(tap_block) {
        edits.push((
            tap_block.start_byte(),
            each.start_byte(),
            format!("{} = ", String::from_utf8_lossy(node_bytes(source, param))),
        ));
    }
    if let Some(close) = tap_close(tap_block) {
        edits.push((
            trim_indent(source, close.start_byte()),
            close.end_byte(),
            String::new(),
        ));
    }
}

/// Closing `end`/`}` token of a block.
fn tap_close<'a>(tap_block: Node<'a>) -> Option<Node<'a>> {
    tap_block
        .children(&mut tap_block.walk())
        .find(|c| matches!(c.kind(), "end" | "}"))
}

/// Byte just before `at` after trimming spaces/tabs.
fn trim_indent(source: &SourceFile, at: usize) -> usize {
    let bytes = source.as_bytes();
    let mut s = at;
    while s > 0 && (bytes[s - 1] == b' ' || bytes[s - 1] == b'\t') {
        s -= 1;
    }
    s
}

/// `dest = ` before the each; delete the trailing `dest` read line.
fn assignment_edits(
    source: &SourceFile,
    asgn: Node<'_>,
    each: Node<'_>,
    dest_name: &[u8],
    edits: &mut Vec<(usize, usize, String)>,
) {
    edits.push((asgn.start_byte(), each.start_byte(), format!(
        "{} = ",
        String::from_utf8_lossy(dest_name)
    )));
    if let Some(read) = trailing_read(source, each, dest_name) {
        let (s, e) = line_range(source, read);
        edits.push((s, e, String::new()));
    }
}

fn detect<'a>(
    source: &SourceFile,
    block: Node<'a>,
) -> Option<(usize, usize, String, Vec<(usize, usize, String)>)> {
    let each = each_call(source, block)?;
    let (push, dest, arg) = push_stmt(source, block)?;
    if !suitable_arg(arg) {
        return None;
    }
    let dest_name = node_bytes(source, dest);
    let target = dest::resolve(source, each, dest_name)?;
    let start = each.start_byte();
    let end = each.end_byte();
    Some((start, end, MSG.to_string(), correction(source, each, push, arg, dest_name, target)))
}

impl Cop for MapIntoArray {
    fn name(&self) -> &'static str {
        "Style/MapIntoArray"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["block", "do_block"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((start, end, msg, edits)) = detect(source, node) else {
            return;
        };
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg);
        diag.highlight_length = first_line_width(source, start, end);
        diag.correctable = true;
        for (s, e, t) in edits {
            push_replace(&mut corrections, s, e, t, self.name());
        }
        diag.corrected = true;
        diagnostics.push(diag);
    }
}

/// Visible width of the first line of the span.
fn first_line_width(source: &SourceFile, start: usize, end: usize) -> usize {
    String::from_utf8_lossy(&source.as_bytes()[start..end])
        .lines()
        .next()
        .map_or(1, |l| l.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(MapIntoArray, "cops/style/map_into_array");
}
