//! Style/DoubleCopDisableDirective — more than one disable/todo directive on one line.
//! Reference: rubocop-1.77.0/lib/rubocop/cop/style/double_cop_disable_directive.rb

use crate::cop::shared::{collect_comments, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct DoubleCopDisableDirective;

const MSG: &str = "More than one disable comment on one line.";

/// Count of `# rubocop:disable` / `# rubocop:todo` occurrences in comment text.
fn disable_count(text: &str) -> usize {
    let mut count = 0;
    let mut rest = text;
    while let Some(pos) = rest.find("# rubocop:") {
        let after = &rest[pos + "# rubocop:".len()..];
        if starts_directive(after) {
            count += 1;
            rest = &after["disable".len().min(after.len())..];
        } else {
            rest = after;
        }
    }
    count
}

fn starts_directive(after: &str) -> bool {
    after.starts_with("disable") || after.starts_with("todo")
}

/// Length of the leading disable/todo keyword in `after`.
fn directive_keyword_len(after: &str) -> usize {
    after
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(after.len())
}

/// Autocorrect: join duplicate directives, ` # rubocop:disable` -> `,`.
fn joined_directives(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(pos) = rest.find(" # rubocop:") {
        let after = &rest[pos + " # rubocop:".len()..];
        if starts_directive(after) {
            out.push_str(&rest[..pos]);
            out.push(',');
            rest = &after[directive_keyword_len(after)..];
        } else {
            out.push_str(&rest[..pos + " # rubocop:".len()]);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

impl Cop for DoubleCopDisableDirective {
    fn name(&self) -> &'static str {
        "Style/DoubleCopDisableDirective"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        for comment in collect_comments(tree.root_node()) {
            let text = String::from_utf8_lossy(node_bytes(source, comment));
            if disable_count(&text) <= 1 {
                continue;
            }
            report(self, source, comment, &text, diagnostics, corrections.as_deref_mut());
        }
    }
}

fn report(
    cop: &DoubleCopDisableDirective,
    source: &SourceFile,
    comment: tree_sitter::Node<'_>,
    text: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(comment.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.to_string());
    diag.highlight_length = node_bytes(source, comment).len();
    if let Some(corr) = corrections {
        corr.push(Correction {
            start: comment.start_byte(),
            end: comment.end_byte(),
            replacement: joined_directives(text),
            cop_name: cop.name(),
            cop_index: 0,
        });
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        DoubleCopDisableDirective,
        "cops/style/double_cop_disable_directive"
    );
}
