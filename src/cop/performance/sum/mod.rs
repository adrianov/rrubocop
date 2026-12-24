//! Performance/Sum — `sum` instead of `inject(:+)` / `reduce`.

mod block;
mod inject;
mod map;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::util::emit_opt;
use block::offense_block;
use inject::offense_inject;
use map::offense_map;

pub struct Sum;

fn good_sum(init: Option<&str>) -> String {
    match init {
        Some("0") | None => "sum".into(),
        Some(v) => format!("sum({v})"),
    }
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<crate::cop::performance::util::Hit> {
    if config.get_f64("TargetRubyVersion", 2.7) < 2.4 {
        return None;
    }
    offense_inject(source, node, config)
        .or_else(|| offense_block(source, node))
        .or_else(|| offense_map(source, node))
}

impl Cop for Sum {
    fn name(&self) -> &'static str {
        "Performance/Sum"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"inject", b"reduce", b"sum"]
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
    crate::cop_fixture_tests!(Sum, "cops/performance/sum");
}
