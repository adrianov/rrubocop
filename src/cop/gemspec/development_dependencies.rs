//! Gemspec/DevelopmentDependencies — development dependencies belong in the
//! `Gemfile` (`EnforcedStyle: Gemfile`/`gems.rb`) or the gemspec
//! (`EnforcedStyle: gemspec`).

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const MSG: &str = "Specify development dependencies in %s.";

pub struct DevelopmentDependencies;

impl Cop for DevelopmentDependencies {
    fn name(&self) -> &'static str {
        "Gemspec/DevelopmentDependencies"
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/*.gemspec", "**/Gemfile", "**/gems.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"add_development_dependency", b"gem"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let name = call_method_name(source, node).unwrap_or(b"");
        let style = config.get_str("EnforcedStyle", "Gemfile");
        if !style_offender(style, name) {
            return;
        }
        let Some(gem) = first_string_literal(source, node) else {
            return;
        };
        if allowed_gems(config).iter().any(|g| *g == gem) {
            return;
        }
        report_style_offense(self, source, node, style, diagnostics);
    }
}

fn style_offender(style: &str, name: &[u8]) -> bool {
    match style {
        "gemspec" => name == b"gem",
        _ => name == b"add_development_dependency",
    }
}

fn report_style_offense(
    cop: &DevelopmentDependencies,
    source: &SourceFile,
    node: Node<'_>,
    style: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, col) = source.offset_to_line_col(node.start_byte());
    let mut diag = cop.diagnostic(source, line, col, MSG.replace("%s", style));
    diag.highlight_length = highlight_len(source, node.start_byte(), node.end_byte());
    diagnostics.push(diag);
}

/// First argument when it is a plain string literal, as its content.
fn first_string_literal(source: &SourceFile, node: Node<'_>) -> Option<String> {
    let args = argument_nodes(node);
    let first = args.first()?;
    if first.kind() != "string" {
        return None;
    }
    let content = first
        .children(&mut first.walk())
        .find(|c| c.kind() == "string_content")?;
    Some(String::from_utf8_lossy(node_bytes(source, content)).into_owned())
}

fn allowed_gems(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedGems")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn highlight_len(source: &SourceFile, start: usize, end: usize) -> usize {
    let bytes = &source.as_bytes()[start..end];
    String::from_utf8_lossy(bytes.split(|&b| b == b'\n').next().unwrap_or(bytes))
        .chars()
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{
        assert_cop_no_offenses_full_with_config, assert_cop_offenses_full_with_config,
    };

    fn config(style: &str, allowed: &[&str]) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        if !allowed.is_empty() {
            cfg.options.insert(
                "AllowedGems".into(),
                serde_yml::Value::from(allowed.to_vec()),
            );
        }
        cfg
    }

    const OFFENSE: &[u8] = b"# rrubocop-filename: example.gemspec\nGem::Specification.new do |spec|\n  spec.add_development_dependency \"bundler\"\n# rrubocop-expect: 2:2 Gemspec/DevelopmentDependencies: Specify development dependencies in Gemfile.\nend\n";

    #[test]
    fn gemfile_style_offense() {
        assert_cop_offenses_full_with_config(&DevelopmentDependencies, OFFENSE, config("Gemfile", &[]));
    }

    #[test]
    fn gems_rb_style_message() {
        let src = b"# rrubocop-filename: example.gemspec\nGem::Specification.new do |spec|\n  spec.add_development_dependency \"bundler\"\n# rrubocop-expect: 2:2 Gemspec/DevelopmentDependencies: Specify development dependencies in gems.rb.\nend\n";
        assert_cop_offenses_full_with_config(&DevelopmentDependencies, src, config("gems.rb", &[]));
    }

    #[test]
    fn allowed_gems_suppressed() {
        assert_cop_no_offenses_full_with_config(
            &DevelopmentDependencies,
            OFFENSE,
            config("Gemfile", &["bundler"]),
        );
    }

    #[test]
    fn gemspec_style_flags_gemfile_gem_calls() {
        let src = b"# rrubocop-filename: Gemfile\ngem \"rspec\"\n# rrubocop-expect: 1:0 Gemspec/DevelopmentDependencies: Specify development dependencies in gemspec.\ngem \"allowed\"\nruby \"3.2\"\n";
        assert_cop_offenses_full_with_config(
            &DevelopmentDependencies,
            src,
            config("gemspec", &["allowed"]),
        );
    }

    #[test]
    fn gemspec_style_ignores_add_development_dependency() {
        assert_cop_no_offenses_full_with_config(
            &DevelopmentDependencies,
            OFFENSE,
            config("gemspec", &[]),
        );
    }
}
