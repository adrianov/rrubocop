//! Rails/UnknownEnv — flag unknown `Rails.env` predicates / comparisons.

mod checks;
mod suggest;

use tree_sitter::Node;

use super::util::{emit, emit_opt};
use crate::cop::{Cop, CopConfig, Severity};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct UnknownEnv;

fn environments(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("Environments")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| {
            vec![
                "development".into(),
                "test".into(),
                "production".into(),
            ]
        })
}

fn supports_local(config: &CopConfig) -> bool {
    config.get_f64("TargetRailsVersion", 7.1) >= 7.1
}

impl Cop for UnknownEnv {
    fn name(&self) -> &'static str {
        "Rails/UnknownEnv"
    }

    fn default_severity(&self) -> Severity {
        Severity::Warning
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "binary", "case"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let envs = environments(config);
        let with_local = supports_local(config);
        match node.kind() {
            "case" => {
                for hit in checks::case_hits(source, node, &envs) {
                    emit(self, source, hit, diagnostics, &mut corrections);
                }
            }
            "binary" => emit_opt(
                self,
                source,
                checks::equal_hit(source, node, &envs),
                diagnostics,
                &mut corrections,
            ),
            _ => {
                emit_opt(
                    self,
                    source,
                    checks::predicate_hit(source, node, &envs, with_local),
                    diagnostics,
                    &mut corrections,
                );
                emit_opt(
                    self,
                    source,
                    checks::equal_hit(source, node, &envs),
                    diagnostics,
                    &mut corrections,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(UnknownEnv, "cops/rails/unknown_env");
}
