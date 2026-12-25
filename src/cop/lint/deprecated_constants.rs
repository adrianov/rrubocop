use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::{Diagnostic, Severity};
use crate::parse::source::SourceFile;

/// Lint/DeprecatedConstants — references to deprecated constants.
pub struct DeprecatedConstants;


/// `DeprecatedConstants` defaults (match the gem's configured defaults).
const DEFAULTS: &[(&str, Option<&str>, &str)] = &[
    ("NIL", Some("nil"), "2.4"),
    ("TRUE", Some("true"), "2.4"),
    ("FALSE", Some("false"), "2.4"),
    ("Net::HTTPServerException", Some("Net::HTTPClientException"), "2.6"),
    ("Random::DEFAULT", Some("Random.new"), "3.0"),
    ("Struct::Group", Some("Etc::Group"), "3.0"),
    ("Struct::Passwd", Some("Etc::Passwd"), "3.0"),
];

type Table = Vec<(String, Option<String>, Option<String>)>;

fn table_from_config(config: &CopConfig) -> Table {
    let Some(value) = config.options.get("DeprecatedConstants") else {
        return DEFAULTS
            .iter()
            .map(|(k, a, v)| (k.to_string(), a.map(|s| s.to_string()), Some(v.to_string())))
            .collect();
    };
    let mut table = Vec::new();
    if let Some(map) = value.as_mapping() {
        for (key, spec) in map {
            table.push(spec_entry(key, spec));
        }
    }
    table
}

fn spec_entry(key: &serde_yml::Value, spec: &serde_yml::Value) -> (String, Option<String>, Option<String>) {
    let field = |name: &str| {
        spec.get(name).and_then(|v| v.as_str()).map(|s| s.to_string())
    };
    (
        key.as_str().unwrap_or_default().to_string(),
        field("Alternative"),
        field("DeprecatedVersion"),
    )
}

/// Table key: source text with a leading cbase dropped (`::NIL` → `NIL`).
fn table_key(source: &SourceFile, node: Node<'_>) -> String {
    let bytes = &source.as_bytes()[node.start_byte()..node.end_byte()];
    let trimmed = if bytes.starts_with(b"::") {
        &bytes[2..]
    } else {
        bytes
    };
    String::from_utf8_lossy(trimmed).into_owned()
}

fn message(alt: Option<&str>, bad: &str, version: Option<&str>) -> String {
    let dep = dep_suffix(version);
    match alt {
        Some(alt) => format!("Use `{alt}` instead of `{bad}`{dep}"),
        None => format!("Do not use `{bad}`{dep}"),
    }
}

fn dep_suffix(version: Option<&str>) -> String {
    match version {
        Some(v) => format!(", deprecated since Ruby {v}"),
        None => String::new(),
    }
}

impl Cop for DeprecatedConstants {
    fn name(&self) -> &'static str {
        "Lint/DeprecatedConstants"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["constant", "scope_resolution"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<Correction>>,
    ) {
        // Inner name of `Foo::NIL` is part of the parent path node.
        if node.parent().map(|p| p.kind()) == Some("scope_resolution") {
            return;
        }
        let table = table_from_config(config);
        let key = table_key(source, node);
        let Some((_, alt, version)) = table.iter().find(|(k, _, _)| k == &key) else {
            return;
        };
        let text = message(alt.as_deref(), &bad_name(source, node), version.as_deref());
        emit(self, source, node, &text, alt.as_deref(), diagnostics, corrections);
    }
}

fn bad_name(source: &SourceFile, node: Node<'_>) -> String {
    String::from_utf8_lossy(&source.as_bytes()[node.start_byte()..node.end_byte()]).into_owned()
}

fn emit(
    cop: &DeprecatedConstants,
    source: &SourceFile,
    node: Node<'_>,
    text: &str,
    alt: Option<&str>,
    diagnostics: &mut Vec<Diagnostic>,
    mut corrections: Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, text.to_string());
    if let (Some(corr), Some(alt)) = (corrections.as_mut(), alt) {
        corr.push(Correction {
            start: node.start_byte(),
            end: node.end_byte(),
            replacement: alt.to_string(),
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
    crate::cop_fixture_tests!(DeprecatedConstants, "cops/lint/deprecated_constants");
}
