//! Rails/RootPathnameMethods — prefer Pathname IO on `Rails.root` / `public_path`.

mod detect;
mod replace;

use tree_sitter::Node;

use crate::cop::shared::{node_text, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use detect::{open_chained, pathname_method, rails_root_pathname};
use replace::replacement_for;

pub struct RootPathnameMethods;

const MSG: &str = "`{rails_root}` is a `Pathname`, so you can use `{replacement}`.";

fn send_end(node: Node<'_>) -> usize {
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| matches!(c.kind(), "do_block" | "block"))
        .map(|b| b.start_byte())
        .unwrap_or_else(|| node.end_byte())
}

fn replace_end(node: Node<'_>) -> usize {
    if node.kind() == "element_reference" {
        node.end_byte()
    } else {
        send_end(node)
    }
}

fn report(
    cop: &RootPathnameMethods,
    source: &SourceFile,
    node: Node<'_>,
    rails_root: Node<'_>,
    replacement: String,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let msg = MSG
        .replace("{rails_root}", &node_text(source, rails_root))
        .replace("{replacement}", &replacement);
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg);
    if push_replace(
        corrections,
        node.start_byte(),
        replace_end(node),
        replacement,
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

fn check_call(
    cop: &RootPathnameMethods,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if open_chained(source, node) {
        return;
    }
    let Some((method, path, args)) =
        pathname_method(source, node, config.get_f64("TargetRubyVersion", 2.7))
    else {
        return;
    };
    let Some(rails_root) = rails_root_pathname(source, path) else {
        return;
    };
    report(
        cop,
        source,
        node,
        rails_root,
        replacement_for(source, node, path, method, &args, config),
        diagnostics,
        corrections,
    );
}

impl Cop for RootPathnameMethods {
    fn name(&self) -> &'static str {
        "Rails/RootPathnameMethods"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "element_reference"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_call(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RootPathnameMethods, "cops/rails/root_pathname_methods");
}
