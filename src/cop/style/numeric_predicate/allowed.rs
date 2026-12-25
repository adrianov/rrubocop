//! Exemption logic for NumericPredicate: allowed methods/patterns and ancestors.

use tree_sitter::Node;

use crate::cop::CopConfig;
use crate::cop::shared::call_method_name;
use crate::parse::source::SourceFile;

fn option_names<'a>(config: &'a CopConfig, key: &str) -> impl Iterator<Item = &'a str> {
    config
        .options
        .get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| seq.iter().filter_map(|x| x.as_str()))
        .into_iter()
        .flatten()
}

pub(super) fn allowed_name(name: &[u8], config: &CopConfig) -> bool {
    option_names(config, "AllowedMethods").any(|s| s.as_bytes() == name)
        || option_names(config, "AllowedPatterns").any(|s| regex_matches(name, s.as_bytes()))
}

fn regex_matches(name: &[u8], pattern: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(name) else {
        return false;
    };
    let Ok(p) = std::str::from_utf8(pattern) else {
        return false;
    };
    regex::Regex::new(p).is_ok_and(|re| re.is_match(s))
}

fn ancestor_name_allowed(source: &SourceFile, ancestor: Node<'_>, config: &CopConfig) -> bool {
    if matches!(ancestor.kind(), "block" | "do_block") {
        return ancestor.parent().is_some_and(|call| {
            let name = call_method_name(source, call).unwrap_or(b"");
            !name.is_empty() && allowed_name(name, config)
        });
    }
    if matches!(ancestor.kind(), "call" | "command" | "command_call") {
        let name = call_method_name(source, ancestor).unwrap_or(b"");
        return !name.is_empty() && allowed_name(name, config);
    }
    false
}

pub(super) fn ancestor_allowed(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let mut anc = node.parent();
    while let Some(a) = anc {
        if ancestor_name_allowed(source, a, config) {
            return true;
        }
        anc = a.parent();
    }
    false
}
