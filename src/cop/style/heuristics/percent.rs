//! Heuristic matchers for breadth-first Style cops.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

pub fn matches_bare_percent_literals(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    match config.get_str("EnforcedStyle", "bare_percent") {
        "bare_percent" => b.starts_with(b"%Q"),
        "percent_q" => is_bare_percent(b),
        _ => false,
    }
}

fn is_bare_percent(b: &[u8]) -> bool {
    b.len() >= 2 && b[0] == b'%' && !b[1].is_ascii_alphanumeric()
}

pub fn matches_command_literal(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "subshell" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    if b.starts_with(b"<<") {
        return false;
    }
    command_literal_offense(b, config)
}

fn command_literal_offense(b: &[u8], config: &CopConfig) -> bool {
    let is_bt = b.starts_with(b"`");
    let is_pct = b.starts_with(b"%x") || b.starts_with(b"%X");
    if !is_bt && !is_pct {
        return false;
    }
    let disallowed_inner =
        !config.get_bool("AllowInnerBackticks", false) && command_body(b, is_bt).contains(&b'`');
    match config.get_str("EnforcedStyle", "backticks") {
        "backticks" => bt_backticks_offense(is_bt, disallowed_inner),
        "percent_x" => is_bt,
        "mixed" => mixed_offense(is_bt, b.contains(&b'\n'), disallowed_inner),
        _ => false,
    }
}

fn bt_backticks_offense(is_bt: bool, disallowed_inner: bool) -> bool {
    if is_bt {
        disallowed_inner
    } else {
        !disallowed_inner
    }
}

fn mixed_offense(is_bt: bool, multiline: bool, disallowed_inner: bool) -> bool {
    if is_bt {
        multiline || disallowed_inner
    } else {
        !multiline && !disallowed_inner
    }
}

fn command_body(b: &[u8], is_bt: bool) -> &[u8] {
    if is_bt {
        b.get(1..b.len().saturating_sub(1)).unwrap_or(b)
    } else {
        b.get(3..b.len().saturating_sub(1)).unwrap_or(b)
    }
}

pub fn matches_percent_q_literals(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "string" {
        return false;
    }
    let b = &source.as_bytes()[node.start_byte()..node.end_byte()];
    match config.get_str("EnforcedStyle", "lower_case_q") {
        "lower_case_q" => b.starts_with(b"%Q") && percent_q_case_safe(node, b),
        "upper_case_q" => b.starts_with(b"%q") && percent_q_case_safe(node, b),
        _ => false,
    }
}

fn percent_q_case_safe(node: Node<'_>, b: &[u8]) -> bool {
    if has_interpolation_child(node) {
        return false;
    }
    let body = b.get(3..b.len().saturating_sub(1)).unwrap_or(b);
    !body.contains(&b'\\') && !body.windows(2).any(|w| w == [b'#', b'{'])
}

fn has_interpolation_child(node: Node<'_>) -> bool {
    let mut cur = node.walk();
    node.named_children(&mut cur)
        .any(|ch| ch.kind() == "interpolation")
}
