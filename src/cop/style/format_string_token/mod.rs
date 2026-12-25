//! Style/FormatStringToken — consistent style for format-string tokens.

mod context;
mod cursor;
mod parser;

use tree_sitter::Node;

use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use context::{allowed_method, contents_range, has_interpolation, typical_context};
use cursor::Seq;
use parser::parse_sequences;

pub struct FormatStringToken;

fn style_text(style: &str) -> &'static str {
    match style {
        "annotated" => "annotated tokens (like `%<foo>s`)",
        "template" => "template tokens (like `%{foo}`)",
        _ => "unannotated tokens (like `%s`)",
    }
}

impl Cop for FormatStringToken {
    fn name(&self) -> &'static str {
        "Style/FormatStringToken"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["string"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        if string_source_is_file_pseudo(source, node) || has_interpolation(node) {
            return;
        }
        let Some((cstart, cend)) = contents_range(source, node) else {
            return;
        };
        if cend <= cstart || !source.as_bytes()[cstart..cend].contains(&b'%') {
            return;
        }
        // AllowedMethods / AllowedPatterns on the nearest enclosing call.
        if method_allowed(source, node, config) {
            return;
        }
        let enforced = config.get_str("EnforcedStyle", "annotated");
        let detections = detections(source, node, config, cstart, cend);
        if detections.is_empty() {
            return;
        }
        if !reportable(&detections, enforced, config) {
            return;
        }
        report(self, source, enforced, cstart, &detections, corrections, diagnostics);
    }
}

/// Nearest enclosing call whose method is allowed by config.
fn method_allowed(source: &SourceFile, node: Node<'_>, config: &CopConfig) -> bool {
    let mut parent = node.parent();
    while let Some(p) = parent {
        if matches!(p.kind(), "call" | "command" | "command_call") {
            if let Some(m) = p.child_by_field_name("method") {
                let name = &source.as_bytes()[m.start_byte()..m.end_byte()];
                return allowed_method(config, name);
            }
            break;
        }
        parent = p.parent();
    }
    false
}

/// Sequences needing a style change (unannotated outside format context pass).
fn detections(
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    cstart: usize,
    cend: usize,
) -> Vec<Seq> {
    let conservative = config.get_str("Mode", "aggressive") == "conservative";
    let typical = typical_context(source, node);
    let contents = &source.as_bytes()[cstart..cend];
    parse_sequences(contents)
        .into_iter()
        .filter(|seq| {
            if seq.percent() {
                return false;
            }
            let allowed_string = (seq.style() == "unannotated" || conservative) && !typical;
            !allowed_string
        })
        .collect()
}

/// Unannotated-only gate: threshold and all-correctable checks (reference).
fn reportable(detections: &[Seq], enforced: &str, config: &CopConfig) -> bool {
    if !detections.iter().all(|s| s.style() == "unannotated") {
        return true;
    }
    let max_unannotated = config.get_usize("MaxUnannotatedPlaceholdersAllowed", 1);
    detections.len() > max_unannotated
        && detections.iter().all(|s| correctable(s.type_char, enforced))
}

/// One diagnostic per detection whose style differs and is correctable.
fn report(
    cop: &FormatStringToken,
    source: &SourceFile,
    enforced: &str,
    cstart: usize,
    detections: &[Seq],
    mut corrections: Option<&mut Vec<crate::correction::Correction>>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for seq in detections {
        if seq.style() == enforced || !correctable(seq.type_char, enforced) {
            continue;
        }
        let message =
            format!("Prefer {} over {}.", style_text(enforced), style_text(seq.style()));
        let (line, col) = source.offset_to_line_col(cstart + seq.begin);
        let mut diag = cop.diagnostic(source, line, col, message);
        if let Some(corr) = corrections.as_deref_mut() {
            if let Some(replacement) = correction(enforced, seq) {
                corr.push(crate::correction::Correction {
                    start: cstart + seq.begin,
                    end: cstart + seq.end,
                    replacement,
                    cop_name: cop.name(),
                    cop_index: 0,
                });
                diag.corrected = true;
            }
        }
        diagnostics.push(diag);
    }
}

/// Reference `correctable_sequence?`.
fn correctable(type_char: u8, enforced: &str) -> bool {
    type_char == b's' || enforced == "annotated" || enforced == "unannotated"
}

/// Reference `autocorrect_sequence` (returns None when uncorrectable).
fn correction(enforced: &str, seq: &Seq) -> Option<String> {
    let name = seq.name.as_ref()?;
    match enforced {
        "annotated" => Some(format!(
            "%<{name}>{}{}{}{}",
            seq.flags,
            seq.width,
            seq.precision,
            if seq.style() == "template" { "s".to_string() } else { seq.type_char_str() }
        )),
        "template" => Some(format!(
            "%{}{}{}{{{}}}",
            seq.flags, seq.width, seq.precision, name
        )),
        _ => None,
    }
}

fn string_source_is_file_pseudo(source: &SourceFile, node: Node<'_>) -> bool {
    let bytes = &source.as_bytes()[node.start_byte()..node.end_byte()];
    bytes == b"__FILE__"
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FormatStringToken, "cops/style/format_string_token");

    fn config(enforced: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(enforced));
        cfg
    }

    #[test]
    fn template_style_flags_annotated_and_unannotated() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FormatStringToken,
            b"format('%<greeting>s', greeting: 'Hello')\n        ^^^^^^^^^^^^^ Style/FormatStringToken: Prefer template tokens (like `%{foo}`) over annotated tokens (like `%<foo>s`).\nformat('%s %s.', 'Hello', 'world')\n        ^^ Style/FormatStringToken: Prefer template tokens (like `%{foo}`) over unannotated tokens (like `%s`).\n           ^^ Style/FormatStringToken: Prefer template tokens (like `%{foo}`) over unannotated tokens (like `%s`).\nformat('%{greeting}', greeting: 'Hello')\n",
            config("template"),
        );
    }

    #[test]
    fn unannotated_style_flags_named_tokens() {
        crate::testutil::assert_cop_offenses_full_with_config(
            &FormatStringToken,
            b"format('%{greeting}', greeting: 'Hello')\n        ^^^^^^^^^^^ Style/FormatStringToken: Prefer unannotated tokens (like `%s`) over template tokens (like `%{foo}`).\nformat('%<greeting>s', greeting: 'Hello')\n        ^^^^^^^^^^^^^ Style/FormatStringToken: Prefer unannotated tokens (like `%s`) over annotated tokens (like `%<foo>s`).\nformat('%s', 'Hello')\n",
            config("unannotated"),
        );
    }

    #[test]
    fn allowed_methods_skip_strings() {
        let mut cfg = config("annotated");
        cfg.options.insert(
            "AllowedMethods".into(),
            serde_yml::Value::from(vec!["redirect".to_string()]),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FormatStringToken,
            b"redirect('foo/%{bar_id}')\n",
            cfg,
        );
    }

    #[test]
    fn allowed_patterns_skip_strings() {
        let mut cfg = config("annotated");
        cfg.options.insert(
            "AllowedPatterns".into(),
            serde_yml::Value::from(vec!["^red".to_string()]),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FormatStringToken,
            b"redirect('foo/%{bar_id}')\n",
            cfg,
        );
    }

    #[test]
    fn max_unannotated_zero_flags_single_token() {
        let mut cfg = config("annotated");
        cfg.options
            .insert("MaxUnannotatedPlaceholdersAllowed".into(), serde_yml::Value::from(0));
        crate::testutil::assert_cop_offenses_full_with_config(
            &FormatStringToken,
            b"format('%06d', 10)\n        ^^^^ Style/FormatStringToken: Prefer annotated tokens (like `%<foo>s`) over unannotated tokens (like `%s`).\n",
            cfg,
        );
    }

    #[test]
    fn conservative_mode_checks_only_format_calls() {
        let mut cfg = config("annotated");
        cfg.options
            .insert("Mode".into(), serde_yml::Value::from("conservative"));
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FormatStringToken,
            b"foo(\"%{greeting}\")\nurl = 'path/%{id}'\n",
            cfg.clone(),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &FormatStringToken,
            b"format(\"%{greeting}\", greeting: 'Hello')\n        ^^^^^^^^^^^ Style/FormatStringToken: Prefer annotated tokens (like `%<foo>s`) over template tokens (like `%{foo}`).\n",
            cfg,
        );
    }
}
