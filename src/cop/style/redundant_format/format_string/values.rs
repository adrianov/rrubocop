//! Argument literal values for Style/RedundantFormat.

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

use super::plain_str;
use super::parse::Value;

pub(crate) fn arg_value(source: &SourceFile, node: Node<'_>) -> Option<Value> {
    match node.kind() {
        "string" => Some(Value::Str(plain_str(source, node)?)),
        "simple_symbol" | "symbol" => Some(Value::Str(symbol_name(source, node))),
        "true" | "false" | "integer" | "float" | "rational" | "complex" => {
            Some(Value::Str(node_text(source, node)))
        }
        // `format('%s', nil)` renders the empty string; numeric types reject nil
        // before rendering, so an empty value never reaches them.
        "nil" => Some(Value::Str(String::new())),
        _ => None,
    }
}

fn symbol_name(source: &SourceFile, node: Node<'_>) -> String {
    node_text(source, node).trim_start_matches(':').to_string()
}

pub(crate) fn integer_parse(v: &str) -> Option<i64> {
    v.trim().parse::<i64>().ok()
}

pub(crate) fn float_parse(v: &str) -> Option<f64> {
    v.trim().parse::<f64>().ok()
}

pub(crate) fn is_numeric_kind(node: Node<'_>) -> bool {
    matches!(node.kind(), "integer" | "float" | "rational" | "complex" | "string")
}

