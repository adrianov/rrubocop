//! Performance/StringIdentifierArgument — symbol instead of string identifier args.

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, named_kids, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::{emit_opt, plain_string, Hit};

pub struct StringIdentifierArgument;

const COMMAND: &[&[u8]] = &[
    b"alias_method",
    b"attr_accessor",
    b"attr_reader",
    b"attr_writer",
    b"autoload",
    b"autoload?",
    b"private",
    b"private_constant",
    b"protected",
    b"public",
    b"public_constant",
    b"module_function",
];
const MULTI: &[&[u8]] = &[
    b"attr_accessor",
    b"attr_reader",
    b"attr_writer",
    b"private",
    b"private_constant",
    b"protected",
    b"public",
    b"public_constant",
    b"module_function",
];
const NAMES: &[&[u8]] = &[
    b"class_variable_defined?",
    b"const_set",
    b"define_method",
    b"instance_method",
    b"method_defined?",
    b"private_class_method?",
    b"private_method_defined?",
    b"protected_method_defined?",
    b"public_class_method",
    b"public_instance_method",
    b"public_method_defined?",
    b"remove_class_variable",
    b"remove_method",
    b"undef_method",
    b"class_variable_get",
    b"class_variable_set",
    b"deprecate_constant",
    b"remove_const",
    b"ruby2_keywords",
    b"define_singleton_method",
    b"instance_variable_defined?",
    b"instance_variable_get",
    b"instance_variable_set",
    b"method",
    b"public_method",
    b"public_send",
    b"remove_instance_variable",
    b"respond_to?",
    b"send",
    b"singleton_method",
    b"__send__",
    b"alias_method",
    b"attr_accessor",
    b"attr_reader",
    b"attr_writer",
    b"autoload",
    b"autoload?",
    b"private",
    b"private_constant",
    b"protected",
    b"public",
    b"public_constant",
    b"module_function",
];

fn plain_str(node: Node<'_>) -> bool {
    node.kind() == "string"
        && named_kids(node)
            .iter()
            .all(|c| matches!(c.kind(), "string_content" | "escape_sequence"))
}

fn symbol_inspect(value: &str) -> String {
    let ok = {
        let mut chars = value.chars();
        let first_ok = chars
            .next()
            .is_some_and(|c| c == '@' || c == '$' || c.is_ascii_alphabetic() || c == '_');
        first_ok
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '=' | '?' | '!'))
            && !value.contains("::")
    };
    if ok {
        format!(":{value}")
    } else {
        format!(":\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn target_args<'a>(source: &SourceFile, node: Node<'a>) -> Vec<Node<'a>> {
    let method = call_method_name(source, node).unwrap_or(b"");
    let args = argument_nodes(node);
    if method == b"alias_method" {
        args.into_iter().take(2).collect()
    } else if MULTI.contains(&method) {
        args
    } else {
        args.into_iter().take(1).collect()
    }
}

fn hits(source: &SourceFile, node: Node<'_>) -> Vec<Hit> {
    let Some(method) = call_method_name(source, node) else {
        return Vec::new();
    };
    if !NAMES.contains(&method) {
        return Vec::new();
    }
    if skip_command(node, method) {
        return Vec::new();
    }
    target_args(source, node)
        .into_iter()
        .filter(|a| plain_str(*a))
        .filter_map(|arg| string_hit(source, arg))
        .collect()
}

fn skip_command(node: Node<'_>, method: &[u8]) -> bool {
    COMMAND.contains(&method) && call_receiver(node).is_some()
}

fn string_hit(source: &SourceFile, arg: Node<'_>) -> Option<Hit> {
    let value = plain_string(source, arg)?;
    if value.contains(' ') || value.contains("::") {
        return None;
    }
    let replacement = symbol_inspect(&value);
    let msg = format!("Use `{replacement}` instead of `{}`.", node_text(source, arg));
    Some(Hit::node(arg, msg).edit(arg.start_byte(), arg.end_byte(), replacement))
}

impl Cop for StringIdentifierArgument {
    fn name(&self) -> &'static str {
        "Performance/StringIdentifierArgument"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        NAMES
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        for hit in hits(source, node) {
            emit_opt(self, source, Some(hit), diagnostics, &mut corrections);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        StringIdentifierArgument,
        "cops/performance/string_identifier_argument"
    );
}
