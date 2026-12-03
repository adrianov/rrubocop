//! Style/RedundantCapitalW heuristic.
use crate::cop::CopConfig;
use crate::cop::style::heuristics::double_quotes_required;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

pub fn matches_redundant_capital_w(
    source: &SourceFile,
    node: Node<'_>,
    _config: &CopConfig,
) -> bool {
    if node.kind() != "string_array" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    b.starts_with(b"%W") && !needs_capital_w(source, node)
}

fn needs_capital_w(source: &SourceFile, node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur).any(|ch| {
        if ch.kind() != "bare_string" {
            return false;
        }
        let mut c2 = ch.walk();
        if ch.named_children(&mut c2)
            .any(|n| n.kind() == "interpolation")
        {
            return true;
        }
        double_quotes_required(&source.as_bytes()[ch.start_byte()..ch.end_byte()])
    })
}
