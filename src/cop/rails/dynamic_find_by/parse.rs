//! Dynamic find_by_* method parsing and allow-lists.

use regex::Regex;

use crate::cop::CopConfig;

pub(super) fn allowed_methods(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedMethods")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| vec!["find_by_sql".into(), "find_by_token_for".into()])
}

pub(super) fn allowed_receivers(config: &CopConfig) -> Vec<String> {
    config
        .options
        .get("AllowedReceivers")
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_else(|| vec!["Gem::Specification".into(), "page".into()])
}

pub(super) fn receiver_allowed(recv: &str, allowed: &[String]) -> bool {
    allowed
        .iter()
        .any(|r| recv == r || recv.ends_with(&format!("::{r}")) || recv.ends_with(r))
}

fn bang_name(bang: bool) -> String {
    if bang {
        "find_by!".to_string()
    } else {
        "find_by".to_string()
    }
}

pub(super) fn static_method_name(method: &str) -> Option<(String, Vec<String>)> {
    let re = Regex::new(r"^find_by_(.+?)(!)?$").ok()?;
    let caps = re.captures(method)?;
    Some((
        bang_name(caps.get(2).is_some()),
        caps.get(1)?
            .as_str()
            .split("_and_")
            .map(str::to_string)
            .collect(),
    ))
}
