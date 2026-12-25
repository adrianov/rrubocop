//! Style/RedundantArgument — arguments implied by the method defaults.

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, named_kids, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

mod config;
mod literals;

use config::{ConfiguredArg, configured_arg};
use literals::argument_matches;

pub struct RedundantArgument;

const NO_RECEIVER_METHODS: [&[u8]; 2] = [b"exit", b"exit!"];

/// Sole argument and its configured default when the call is a candidate.
fn candidate<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, Node<'a>, ConfiguredArg)> {
    let name = call_method_name(source, node)?;
    if call_receiver(node).is_none() && !NO_RECEIVER_METHODS.contains(&name) {
        return None;
    }
    let args = node.child_by_field_name("arguments")?;
    let arg_nodes = named_kids(args);
    if arg_nodes.len() != 1 {
        return None;
    }
    let arg = arg_nodes[0];
    let configured = configured_arg(name, config)?;
    argument_matches(source, arg, &configured).then_some((args, arg, configured))
}

/// Offense range: `(...)` incl. parens, or the arg + surrounding hspace.
fn offense_span(source: &SourceFile, args: Node<'_>, arg: Node<'_>) -> (usize, usize) {
    if args_has_parens(args) {
        return (args.start_byte(), args.end_byte());
    }
    let bytes = source.as_bytes();
    let mut s = arg.start_byte();
    while s > 0 && matches!(bytes[s - 1], b' ' | b'\t') {
        s -= 1;
    }
    let mut e = arg.end_byte();
    while e < bytes.len() && matches!(bytes[e], b' ' | b'\t') {
        e += 1;
    }
    (s, e)
}

fn args_has_parens(args: Node<'_>) -> bool {
    let mut cur = args.walk();
    args.children(&mut cur)
        .any(|c| !c.is_named() && c.kind() == "(")
}

impl Cop for RedundantArgument {
    fn name(&self) -> &'static str {
        "Style/RedundantArgument"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    // Methods is user-configurable, so every call is dispatched (empty
    // interested_call_names) and gated inside check_node.
    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "csend"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((args, arg, _configured)) = candidate(source, node, config) else {
            return;
        };
        let (start, end) = offense_span(source, args, arg);
        let msg = format!(
            "Argument {} is redundant because it is implied by default.",
            node_text(source, arg)
        );
        let (line, col) = source.offset_to_line_col(start);
        let mut diag = self.diagnostic(source, line, col, msg);
        if let Some(corr) = corrections.as_deref_mut() {
            corr.push(Correction {
                start,
                end,
                replacement: String::new(),
                cop_name: self.name(),
                cop_index: 0,
            });
            diag.corrected = true;
        }
        diagnostics.push(diag);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(RedundantArgument, "cops/style/redundant_argument");
    #[test]
    fn custom_methods_deep_merge_with_defaults() {
        let mut methods = serde_yml::Mapping::new();
        methods.insert(serde_yml::Value::from("foo"), serde_yml::Value::from(2));
        let mut c = CopConfig::default();
        c.options
            .insert("Methods".into(), serde_yml::Value::Mapping(methods));
        crate::testutil::assert_cop_offenses_full_with_config(
            &RedundantArgument,
            b"A.foo(2)\n     ^^^ Style/RedundantArgument: Argument 2 is redundant because it is implied by default.\n",
            c.clone(),
        );
        // defaults survive the merge
        crate::testutil::assert_cop_offenses_full_with_config(
            &RedundantArgument,
            b"arr.join('')\n        ^^^^ Style/RedundantArgument: Argument '' is redundant because it is implied by default.\n",
            c,
        );
    }
}
