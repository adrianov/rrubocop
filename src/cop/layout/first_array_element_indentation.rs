//! Layout/FirstArrayElementIndentation — first element and `]` of a multiline `[` array.

use tree_sitter::Node;

use crate::cop::layout::first_element_indent::{
    code_before, paren_col, parent_key_col, report_at,
};
use crate::cop::shared;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FirstArrayElementIndentation;

#[derive(Clone, Copy)]
enum Base {
    AfterParen,
    ParentKey,
    LineStart,
    LeftBracket,
}

impl Base {
    fn description(self) -> &'static str {
        match self {
            Self::AfterParen => "the first position after the preceding left parenthesis",
            Self::ParentKey => "the parent hash key",
            Self::LineStart => "the start of the line where the left square bracket is",
            Self::LeftBracket => "the position of the opening bracket",
        }
    }

    fn bracket_message(self) -> &'static str {
        match self {
            Self::AfterParen => {
                "Indent the right bracket the same as the first position after the preceding left parenthesis."
            }
            Self::ParentKey => "Indent the right bracket the same as the parent hash key.",
            Self::LineStart => {
                "Indent the right bracket the same as the start of the line where the left bracket is."
            }
            Self::LeftBracket => "Indent the right bracket the same as the left bracket.",
        }
    }
}

fn array_elems<'a>(array: Node<'a>) -> Vec<Node<'a>> {
    let mut cur = array.walk();
    array
        .named_children(&mut cur)
        .filter(|n| n.kind() != "comment")
        .collect()
}

fn closing_bracket(array: Node<'_>) -> Option<Node<'_>> {
    let mut cur = array.walk();
    array
        .children(&mut cur)
        .find(|c| !c.is_named() && c.kind() == "]")
}

fn indent_base(source: &SourceFile, array: Node<'_>, config: &CopConfig) -> (usize, Base) {
    let style = config.get_str("EnforcedStyle", "special_inside_parentheses");
    if style == "align_brackets" {
        return (shared::node_col(source, array), Base::LeftBracket);
    }
    if let Some(col) = parent_key_col(source, array) {
        return (col, Base::ParentKey);
    }
    if style == "special_inside_parentheses" {
        if let Some(col) = paren_col(source, array, config) {
            return (col + 1, Base::AfterParen);
        }
    }
    (
        shared::line_indent(source, array.start_byte()),
        Base::LineStart,
    )
}

fn check_first_elem(
    cop: &dyn Cop,
    source: &SourceFile,
    array: Node<'_>,
    base_col: usize,
    kind: Base,
    width: usize,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(first) = array_elems(array).first().copied() else {
        return;
    };
    if shared::node_line(source, first) == shared::node_line(source, array) {
        return;
    }
    report_at(
        cop,
        source,
        first,
        base_col + width,
        format!(
            "Use {width} spaces for indentation in an array, relative to {}.",
            kind.description()
        ),
        diagnostics,
        corrections,
    );
}

fn check_close(
    cop: &dyn Cop,
    source: &SourceFile,
    array: Node<'_>,
    base_col: usize,
    kind: Base,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let Some(close) = closing_bracket(array) else {
        return;
    };
    if code_before(source, close) {
        return;
    }
    report_at(
        cop,
        source,
        close,
        base_col,
        kind.bracket_message().to_string(),
        diagnostics,
        corrections,
    );
}

fn check_array(
    cop: &dyn Cop,
    source: &SourceFile,
    array: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if source.as_bytes().get(array.start_byte()) != Some(&b'[') {
        return;
    }
    if config.get_str("EnforcedStyle", "special_inside_parentheses") != "consistent"
        && config.get_bool("FixedArgumentIndentation", false)
    {
        return;
    }
    let width = config.get_usize("IndentationWidth", 2);
    let (base_col, kind) = indent_base(source, array, config);
    check_first_elem(
        cop,
        source,
        array,
        base_col,
        kind,
        width,
        diagnostics,
        corrections,
    );
    check_close(cop, source, array, base_col, kind, diagnostics, corrections);
}

impl Cop for FirstArrayElementIndentation {
    fn name(&self) -> &'static str {
        "Layout/FirstArrayElementIndentation"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["array"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        check_array(self, source, node, config, diagnostics, &mut corrections);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cop::CopConfig;

    crate::cop_fixture_tests!(
        FirstArrayElementIndentation,
        "cops/layout/first_array_element_indentation"
    );

    fn config_with(key: &str, value: &str) -> CopConfig {
        let mut config = CopConfig::default();
        config
            .options
            .insert(key.into(), serde_yml::Value::String(value.into()));
        config
    }

    #[test]
    fn align_brackets_uses_opening_bracket_column() {
        let cfg = config_with("EnforcedStyle", "align_brackets");
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FirstArrayElementIndentation,
            b"a = [\n      :x\n    ]\n",
            cfg.clone(),
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &FirstArrayElementIndentation,
            b"var = [\n  :x\n  ^^ Layout/FirstArrayElementIndentation: Use 2 spaces for indentation in an array, relative to the position of the opening bracket.\n]\n^ Layout/FirstArrayElementIndentation: Indent the right bracket the same as the left bracket.\n",
            cfg,
        );
    }

    #[test]
    fn fixed_argument_indentation_ignores_parentheses() {
        let mut cfg = CopConfig::default();
        cfg.options.insert(
            "FixedArgumentIndentation".into(),
            serde_yml::Value::Bool(true),
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &FirstArrayElementIndentation,
            b"func([\n  :a\n])\n",
            cfg,
        );
    }
}
