//! Security/YAMLLoad — prefer `YAML.safe_load` over `YAML.load` (target ruby <= 3.0).

use tree_sitter::Node;

use crate::cop::shared::{call_method_name, call_receiver, is_const_named, method_node, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct YamlLoad;

impl Cop for YamlLoad {
    fn name(&self) -> &'static str {
        "Security/YAMLLoad"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"load"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        // maximum_target_ruby_version 3.0: cop is disabled on Ruby 3.1+.
        if config.get_f64("TargetRubyVersion", 2.7) > 3.0
            || call_method_name(source, node) != Some(b"load")
        {
            return;
        }
        if !call_receiver(node).is_some_and(|r| is_const_named(source, r, b"YAML")) {
            return;
        }
        let meth = method_node(node).unwrap_or(node);
        push_safe_load_offense(self, source, meth, &mut corrections, diagnostics);
    }
}

fn push_safe_load_offense(
    cop: &YamlLoad,
    source: &SourceFile,
    meth: Node<'_>,
    corrections: &mut Option<&mut Vec<Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let (line, column) = source.offset_to_line_col(meth.start_byte());
    let mut diag = cop.diagnostic(
        source,
        line,
        column,
        "Prefer using `YAML.safe_load` over `YAML.load`.".to_string(),
    );
    if push_replace(
        corrections,
        meth.start_byte(),
        meth.end_byte(),
        "safe_load",
        cop.name(),
    ) {
        diag.corrected = true;
    }
    diagnostics.push(diag);
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(YamlLoad, "cops/security/yaml_load");
}
