//! Style/ArrayIntersect — prefer `Array#intersect?`.
mod detect;
use tree_sitter::Node;
use crate::cop::shared::push_replace;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;
pub struct ArrayIntersect;
impl Cop for ArrayIntersect {
    fn name(&self) -> &'static str { "Style/ArrayIntersect" }
    fn supports_autocorrect(&self) -> bool { true }
    fn safe_autocorrect(&self) -> bool { false }
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call", "block", "binary"]
    }
    fn check_node(&self, source: &SourceFile, node: Node<'_>, config: &CopConfig, diagnostics: &mut Vec<Diagnostic>, mut corrections: Option<&mut Vec<Correction>>) {
        if config.get_f64("TargetRubyVersion", 3.1) * 10.0 < 31.0 { return; }
        let Some(hit) = detect::offense(source, node, config) else { return; };
        let (line, col) = source.offset_to_line_col(hit.start);
        let mut diag = self.diagnostic(source, line, col, format!("Use `{}` instead of `{}`.", hit.replacement, hit.existing));
        if push_replace(&mut corrections, hit.start, hit.end, hit.replacement, self.name()) { diag.corrected = true; }
        diagnostics.push(diag);
    }
}
#[cfg(test)]
mod tests { use super::*; crate::cop_fixture_tests!(ArrayIntersect, "cops/style/array_intersect"); }
