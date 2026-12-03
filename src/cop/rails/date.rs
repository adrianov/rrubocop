//! Rails/Date — prefer `Time.zone.today` over bare `Date.today`.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{
    call_method_name, call_receiver, is_const_named, method_node,
};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct Date;

fn style(config: &CopConfig) -> &str {
    config.get_str("EnforcedStyle", "flexible")
}

fn top_level_date(source: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "constant" => is_const_named(source, node, b"Date"),
        "scope_resolution" if node.child_by_field_name("scope").is_none() => node
            .child_by_field_name("name")
            .is_some_and(|n| is_const_named(source, n, b"Date")),
        _ => false,
    }
}

fn flagged_day(method: &[u8], strict: bool) -> Option<&str> {
    match method {
        b"today" => Some("today"),
        b"current" | b"yesterday" | b"tomorrow" if strict => {
            Some(std::str::from_utf8(method).unwrap_or("today"))
        }
        _ => None,
    }
}

fn zone_day(method: &str) -> &str {
    if method == "current" {
        "today"
    } else {
        method
    }
}

fn deprecated_hit(node: Node<'_>) -> Hit {
    let meth = method_node(node).unwrap_or(node);
    Hit::node(
        meth,
        "`to_time_in_current_zone` is deprecated. Use `in_time_zone` instead.".to_string(),
    )
    .edit(meth.start_byte(), meth.end_byte(), "in_time_zone")
}

fn today_msg(method_s: &str, zone: &str) -> String {
    format!("Do not use `Date.{method_s}` without zone. Use `Time.zone.{zone}` instead.")
}

fn date_call_day<'a>(
    source: &'a SourceFile,
    node: Node<'_>,
    config: &CopConfig,
) -> Option<&'a str> {
    let method = call_method_name(source, node)?;
    if !call_receiver(node).is_some_and(|r| top_level_date(source, r)) {
        return None;
    }
    flagged_day(method, style(config) == "strict")
}

fn date_today_hit(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let method_s = date_call_day(source, node, config)?;
    let zone = zone_day(method_s);
    Some(
        Hit::node(node, today_msg(method_s, zone))
            .edit(node.start_byte(), node.end_byte(), format!("Time.zone.{zone}")),
    )
}

fn offense(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let method = call_method_name(source, node)?;
    if method == b"to_time_in_current_zone" {
        return Some(deprecated_hit(node));
    }
    date_today_hit(source, node, config)
}

impl Cop for Date {
    fn name(&self) -> &'static str {
        "Rails/Date"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn safe_autocorrect(&self) -> bool {
        false
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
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
    crate::cop_fixture_tests!(Date, "cops/rails/date");
}
