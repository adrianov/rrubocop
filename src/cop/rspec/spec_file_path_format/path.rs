//! Path-pattern helpers for RSpec/SpecFilePathFormat.

use std::collections::HashMap;
use std::path::Path;

use regex::Regex;
use tree_sitter::Node;

use crate::cop::rspec::helpers::string_lit_text;
use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn path_ends_with(path: &str, pattern: &str) -> bool {
    let expanded = Path::new(path)
        .canonicalize()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    Regex::new(&format!("{pattern}$"))
        .ok()
        .is_some_and(|re| re.is_match(&expanded))
}

pub(super) fn path_pattern(
    source: &SourceFile,
    class_name: Node<'_>,
    method_arg: Option<Node<'_>>,
    config: &CopConfig,
) -> String {
    let mut pattern = expected_path(source, class_name, config);
    let ignore = ignore_method(method_arg, config);
    if !ignore {
        pattern.push_str(".*");
    }
    if let Some(name) = method_arg.and_then(|n| name_pattern(source, n, ignore)) {
        pattern.push_str(&name);
    }
    pattern.push_str(r"[^/]*_spec\.rb");
    pattern
}

fn ignore_method(method_arg: Option<Node<'_>>, config: &CopConfig) -> bool {
    method_arg.is_none_or(|n| {
        !matches!(n.kind(), "string" | "raw_string") || config.get_bool("IgnoreMethods", false)
    })
}

fn name_pattern(source: &SourceFile, method: Node<'_>, ignore: bool) -> Option<String> {
    if ignore {
        return None;
    }
    let text = string_lit_text(source, method)?;
    Some(
        text.chars()
            .map(|c| if c.is_whitespace() { '_' } else { c })
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect(),
    )
}

fn expected_path(source: &SourceFile, constant: Node<'_>, config: &CopConfig) -> String {
    let mut parts = ancestor_modules(source, constant);
    parts.extend(const_segments(source, constant));
    let transform = custom_transform(config);
    parts
        .into_iter()
        .map(|name| {
            transform
                .get(&name)
                .cloned()
                .unwrap_or_else(|| camel_to_snake(&name))
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn ancestor_modules(source: &SourceFile, node: Node<'_>) -> Vec<String> {
    let mut layers = Vec::new();
    let mut p = node.parent();
    while let Some(cur) = p {
        if matches!(cur.kind(), "class" | "module") {
            if let Some(n) = cur.child_by_field_name("name") {
                layers.push(const_segments(source, n));
            }
        }
        p = cur.parent();
    }
    layers.into_iter().rev().flatten().collect()
}

fn const_segments(source: &SourceFile, node: Node<'_>) -> Vec<String> {
    String::from_utf8_lossy(node_bytes(source, node))
        .split("::")
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

pub(super) fn camel_to_snake(s: &str) -> String {
    Regex::new(r"([A-Z])([A-Z][^A-Z\d]+)")
        .unwrap()
        .replace_all(
            &Regex::new(r"([^A-Z])([A-Z]+)")
                .unwrap()
                .replace_all(s, "${1}_${2}"),
            "${1}_${2}",
        )
        .to_lowercase()
}

fn custom_transform(config: &CopConfig) -> HashMap<String, String> {
    let mut map = HashMap::from([
        ("RuboCop".into(), "rubocop".into()),
        ("RSpec".into(), "rspec".into()),
    ]);
    if let Some(serde_yml::Value::Mapping(m)) = config.options.get("CustomTransform") {
        for (k, v) in m {
            if let (Some(key), Some(val)) = (k.as_str(), v.as_str()) {
                map.insert(key.to_string(), val.to_string());
            }
        }
    }
    map
}
