//! Naming/BlockParameterName — uncommunicative block parameter names.
//!
//! Reference: rubocop 1.77.0 Naming/BlockParameterName + UncommunicativeName mixin.

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct BlockParameterName;

/// Per-name rules shared by Block/MethodParameterName (RuboCop UncommunicativeName).
pub(crate) struct NameRules {
    min_length: usize,
    allow_nums: bool,
    allowed: Vec<String>,
    forbidden: Vec<String>,
}

/// RuboCop default.yml Naming/MethodParameterName AllowedNames.
pub(crate) const METHOD_DEFAULT_ALLOWED: &[&str] = &[
    "as", "at", "by", "cc", "db", "id", "if", "in", "io", "ip", "of", "on", "os", "pp", "to",
];

fn str_list(config: &CopConfig, key: &str, default: &[&str]) -> Vec<String> {
    match config.options.get(key) {
        Some(serde_yml::Value::Sequence(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => default.iter().map(|s| s.to_string()).collect(),
    }
}

pub(crate) fn name_rules(
    config: &CopConfig,
    default_min: usize,
    default_allowed: &[&str],
) -> NameRules {
    NameRules {
        min_length: config.get_usize("MinNameLength", default_min),
        allow_nums: config.get_bool("AllowNamesEndingInNumbers", true),
        allowed: str_list(config, "AllowedNames", default_allowed),
        forbidden: str_list(config, "ForbiddenNames", &[]),
    }
}

/// (full name bytes, extra length for splat sigils) of a parameter node.
fn param_name<'a>(source: &'a SourceFile, arg: Node<'a>) -> Option<(&'a [u8], usize)> {
    match arg.kind() {
        "identifier" => Some((node_bytes(source, arg), 0)),
        "optional_parameter" | "keyword_parameter" | "block_parameter" => {
            arg.child_by_field_name("name").map(|n| (node_bytes(source, n), 0))
        }
        "splat_parameter" => arg.child_by_field_name("name").map(|n| (node_bytes(source, n), 1)),
        "hash_splat_parameter" => {
            arg.child_by_field_name("name").map(|n| (node_bytes(source, n), 2))
        }
        // RuboCop inspects only the first destructured name.
        "destructured_parameter" => first_identifier(arg).map(|n| (node_bytes(source, n), 0)),
        _ => None, // forward_parameter (`...`), hash_splat_nil (`**nil`)
    }
}

fn first_identifier(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() == "identifier" {
        return Some(node);
    }
    let mut cur = node.walk();
    node.children(&mut cur).find_map(first_identifier)
}

pub(crate) fn check_uncommunicative_params(
    cop: &dyn Cop,
    source: &SourceFile,
    params: Node<'_>,
    name_type: &str,
    rules: &NameRules,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for i in 0..params.child_count() {
        let i = i as u32;
        // `|x; local|`: block-local names (field `locals`) are not parameters.
        if params.field_name_for_child(i) == Some("locals") {
            continue;
        }
        let Some(arg) = params.child(i) else {
            continue;
        };
        let Some((full_name, extra)) = param_name(source, arg) else {
            continue;
        };
        check_param_name(cop, source, arg, full_name, extra, name_type, rules, diagnostics);
    }
}

fn check_param_name(
    cop: &dyn Cop,
    source: &SourceFile,
    arg: Node<'_>,
    full_name: &[u8],
    extra: usize,
    name_type: &str,
    rules: &NameRules,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let full = String::from_utf8_lossy(full_name).into_owned();
    // Offense range covers the name plus splat sigils (RuboCop `arg_range`).
    let highlight = full.len() + extra;
    // `_` (and bare `_1`-style unused markers keep their basename) — plain `_` is allowed.
    if full == "_" {
        return;
    }
    let name = full.trim_start_matches('_');
    if rules.allowed.iter().any(|a| *a == name) {
        return;
    }
    // RuboCop's `arg_range` starts at the arg node (covers splat sigils).
    let (line, column) = source.offset_to_line_col(arg.start_byte());
    for msg in param_messages(name, name_type, rules) {
        push_param_diag(cop, source, line, column, highlight, msg, diagnostics);
    }
}

fn param_messages(name: &str, name_type: &str, rules: &NameRules) -> Vec<String> {
    [
        forbidden_message(name, name_type, rules),
        uppercase_message(name, name_type),
        length_message(name, name_type, rules),
        trailing_number_message(name, name_type, rules),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn forbidden_message(name: &str, name_type: &str, rules: &NameRules) -> Option<String> {
    rules
        .forbidden
        .iter()
        .any(|f| *f == name)
        .then(|| format!("Do not use {name} as a name for a {name_type}."))
}

fn uppercase_message(name: &str, name_type: &str) -> Option<String> {
    name.chars()
        .any(|c| c.is_uppercase())
        .then(|| format!("Only use lowercase characters for {name_type}."))
}

fn length_message(name: &str, name_type: &str, rules: &NameRules) -> Option<String> {
    (name.chars().count() < rules.min_length).then(|| {
        format!(
            "{} must be at least {} characters long.",
            capitalize(name_type),
            rules.min_length
        )
    })
}

fn trailing_number_message(name: &str, name_type: &str, rules: &NameRules) -> Option<String> {
    (!rules.allow_nums && name.chars().last().is_some_and(|c| c.is_ascii_digit()))
        .then(|| format!("Do not end {name_type} with a number."))
}

fn push_param_diag(
    cop: &dyn Cop,
    source: &SourceFile,
    line: usize,
    column: usize,
    highlight: usize,
    msg: String,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut diag = cop.diagnostic(source, line, column, msg);
    diag.highlight_length = highlight;
    diagnostics.push(diag);
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

impl Cop for BlockParameterName {
    fn name(&self) -> &'static str {
        "Naming/BlockParameterName"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        // RuboCop's on_block covers `do...end` (`do_block`), `{...}` (`block`),
        // and lambda literals (params on the `lambda` node in tree-sitter).
        &["block", "do_block", "lambda"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        _corrections: Option<&mut Vec<crate::correction::Correction>>,
    ) {
        let Some(params) = node.child_by_field_name("parameters") else {
            return;
        };
        let rules = name_rules(config, 1, &[]);
        check_uncommunicative_params(
            self,
            source,
            params,
            "block parameter",
            &rules,
            diagnostics,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(BlockParameterName, "cops/naming/block_parameter_name");

    fn cfg(mut options: Vec<(&str, serde_yml::Value)>) -> CopConfig {
        let mut config = CopConfig::default();
        for (k, v) in options.drain(..) {
            config.options.insert(k.into(), v);
        }
        config
    }

    #[test]
    fn min_length_option_flags_short_names() {
        let config = cfg(vec![("MinNameLength", serde_yml::Value::Number(3.into()))]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &BlockParameterName,
            b"x { |ab| ab }\n     ^^ Naming/BlockParameterName: Block parameter must be at least 3 characters long.",
            config.clone(),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &BlockParameterName,
            b"x { |abc| abc }",
            config,
        );
    }

    #[test]
    fn allow_nums_false_flags_number_ending() {
        let config = cfg(vec![("AllowNamesEndingInNumbers", serde_yml::Value::Bool(false))]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &BlockParameterName,
            b"x { |num1| num1 }\n     ^^^^ Naming/BlockParameterName: Do not end block parameter with a number.",
            config,
        );
    }

    #[test]
    fn forbidden_and_allowed_names_options() {
        let config = cfg(vec![
            (
                "ForbiddenNames",
                serde_yml::Value::Sequence(vec!["foo1".into(), "foo2".into()]),
            ),
            ("AllowedNames", serde_yml::Value::Sequence(vec!["foo1".into()])),
            ("MinNameLength", serde_yml::Value::Number(3.into())),
        ]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &BlockParameterName,
            b"x { |foo2| foo2 }\n     ^^^^ Naming/BlockParameterName: Do not use foo2 as a name for a block parameter.",
            config.clone(),
        );
        // `foo1` is in AllowedNames, so it skips both the forbidden and the
        // length checks.
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &BlockParameterName,
            b"x { |foo1| foo1 }",
            config,
        );
    }

    #[test]
    fn lambda_params_checked() {
        crate::testutil::assert_cop_offenses_full(
            &BlockParameterName,
            b"u ->(varOne) { varOne }\n     ^^^^^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.",
        );
    }

    #[test]
    fn splat_sigil_included_in_range() {
        // Capitalized names are invalid Ruby, so the splat sigil coverage is
        // pinned via a length offense positioned at `*`.
        let config = cfg(vec![("MinNameLength", serde_yml::Value::Number(3.into()))]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &BlockParameterName,
            b"x { |*ab| ab }\n     ^^^ Naming/BlockParameterName: Block parameter must be at least 3 characters long.",
            config,
        );
    }

    #[test]
    fn forbidden_plus_case_and_length_stack_on_one_param() {
        let config = cfg(vec![
            ("ForbiddenNames", serde_yml::Value::Sequence(vec!["aB".into()])),
            ("MinNameLength", serde_yml::Value::Number(5.into())),
        ]);
        crate::testutil::assert_cop_offenses_full_with_config(
            &BlockParameterName,
            b"x { |aB| aB }\n     ^^ Naming/BlockParameterName: Do not use aB as a name for a block parameter.\n     ^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.\n     ^^ Naming/BlockParameterName: Block parameter must be at least 5 characters long.",
            config,
        );
    }
}
