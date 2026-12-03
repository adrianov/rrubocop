//! Heuristic matchers for Style/EmptyHeredoc, HashSyntax, SymbolArray, WordArray.
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;
use tree_sitter::Node;

#[allow(dead_code)]
pub fn matches_empty_heredoc(source: &SourceFile, node: Node<'_>, _config: &CopConfig) -> bool {
    if node.kind() != "heredoc_body" {
        return false;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|ch| ch.kind() == "heredoc_content")
        .is_some_and(|c| {
            let b = &source.as_bytes()[c.start_byte()..c.end_byte()];
            b.is_empty() || b == b"\n"
        })
}

pub fn matches_hash_syntax(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    if node.kind() != "pair" {
        return false;
    }
    let style = config.get_str("EnforcedStyle", "ruby19");
    let has_rocket = has_anon_child(node, "=>");
    match style {
        "ruby19" => {
            has_rocket && pair_key_is_symbol(source, node) && hash_all_word_symbol_keys(source, node)
        }
        "ruby19_no_mixed_keys" => {
            if hash_all_word_symbol_keys(source, node) {
                has_rocket && pair_key_is_symbol(source, node)
            } else {
                has_anon_child(node, ":")
            }
        }
        "no_mixed_keys" => mixed_keys_offense(source, node),
        "hash_rockets" => has_anon_child(node, ":"),
        _ => false,
    }
}

fn mixed_keys_offense(source: &SourceFile, node: Node<'_>) -> bool {
    let pairs = sibling_pairs(node);
    let mut rocket = false;
    let mut colon = false;
    for p in &pairs {
        rocket |= has_anon_child(*p, "=>");
        colon |= has_anon_child(*p, ":");
    }
    if !(rocket && colon) {
        return false;
    }
    if hash_all_word_symbol_keys(source, node) {
        let want = if has_anon_child(pairs[0], "=>") {
            ":"
        } else {
            "=>"
        };
        has_anon_child(node, want)
    } else {
        has_anon_child(node, ":")
    }
}

fn hash_all_word_symbol_keys(source: &SourceFile, pair: Node<'_>) -> bool {
    let pairs = sibling_pairs(pair);
    !pairs.is_empty() && pairs.iter().all(|p| pair_key_is_symbol(source, *p))
}

fn sibling_pairs(pair: Node<'_>) -> Vec<Node<'_>> {
    let Some(parent) = pair.parent() else {
        return vec![pair];
    };
    if !matches!(parent.kind(), "hash" | "argument_list") {
        return vec![pair];
    }
    let mut cur = parent.walk();
    parent
        .named_children(&mut cur)
        .filter(|n| n.kind() == "pair")
        .collect()
}

fn has_anon_child(node: Node<'_>, kind: &str) -> bool {
    let mut cur = node.walk();
    node.children(&mut cur)
        .any(|ch| !ch.is_named() && ch.kind() == kind)
}

fn pair_key_is_symbol(source: &SourceFile, node: Node<'_>) -> bool {
    let mut c3 = node.walk();
    let Some(key) = node.named_children(&mut c3).next() else {
        return false;
    };
    if !matches!(
        key.kind(),
        "simple_symbol" | "hash_key_symbol" | "delimited_symbol"
    ) {
        return false;
    }
    acceptable_19_symbol(&source.as_bytes()[key.start_byte()..key.end_byte()])
}

fn acceptable_19_symbol(bytes: &[u8]) -> bool {
    let name = strip_leading_colon(bytes);
    if name.ends_with(b"=") || name.starts_with(b"@") || name.starts_with(b"$") {
        return false;
    }
    if name.starts_with(b"'") || name.starts_with(b"\"") {
        return true;
    }
    word_symbol_name(name)
}

fn strip_leading_colon(bytes: &[u8]) -> &[u8] {
    if bytes.starts_with(b":") {
        &bytes[1..]
    } else {
        bytes
    }
}

fn word_symbol_name(name: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(name) else {
        return false;
    };
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if first != '_' && !first.is_ascii_alphabetic() {
        return false;
    }
    let rest: String = chars.collect();
    if rest.is_empty() {
        return true;
    }
    word_symbol_rest(&rest)
}

fn word_symbol_rest(rest: &str) -> bool {
    let (body, last) = rest.split_at(rest.len() - 1);
    let last_ch = last.chars().next().unwrap();
    if last_ch == '?' || last_ch == '!' {
        return body.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    }
    rest.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
