//! Rails/SafeNavigation — prefer `&.` over `try` / `try!`.

mod args;
mod replace;

use tree_sitter::Node;

use super::super::util::{Hit, emit_opt};
use crate::cop::shared::call_method_name;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use args::{argument_nodes, block_pass_sym, sym_name};
use replace::{replace_range, replacement};

pub struct SafeNavigation;

fn convert_try(config: &CopConfig) -> bool {
    config
        .options
        .get("ConvertTry")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

fn ruby_ok(config: &CopConfig) -> bool {
    config.get_f64("TargetRubyVersion", 2.7) >= 2.3
}

fn try_method<'a>(source: &'a SourceFile, node: Node<'_>, config: &CopConfig) -> Option<&'a [u8]> {
    let method = call_method_name(source, node)?;
    if method == b"try" && !convert_try(config) {
        return None;
    }
    matches!(method, b"try" | b"try!").then_some(method)
}

fn symbol_first_arg<'a>(source: &SourceFile, node: Node<'a>) -> Option<Vec<Node<'a>>> {
    let args = argument_nodes(node);
    let first = args.first().copied()?;
    if sym_name(source, first).is_none() && block_pass_sym(source, first).is_none() {
        return None;
    }
    Some(args)
}

fn build_hit(source: &SourceFile, node: Node<'_>, method: &[u8], args: &[Node<'_>]) -> Hit {
    let try_name = std::str::from_utf8(method).unwrap_or("try");
    let mut hit = Hit::node(
        node,
        format!("Use safe navigation (`&.`) instead of `{try_name}`."),
    );
    if let Some(repl) = replacement(source, args) {
        let (start, text) = replace_range(source, node, repl);
        hit = hit.edit(start, node.end_byte(), text);
    }
    hit
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    if !ruby_ok(config) {
        return None;
    }
    let method = try_method(source, node, config)?;
    let args = symbol_first_arg(source, node)?;
    Some(build_hit(source, node, method, &args))
}

impl Cop for SafeNavigation {
    fn name(&self) -> &'static str {
        "Rails/SafeNavigation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"try", b"try!"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(SafeNavigation, "cops/rails/safe_navigation");
}
