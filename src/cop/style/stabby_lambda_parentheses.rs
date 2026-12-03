//! Style/StabbyLambdaParentheses — parentheses around stabby lambda args.

use tree_sitter::Node;

use crate::cop::shared::{node_bytes, push_replace};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct StabbyLambdaParentheses;

const MSG_REQUIRE: &str = "Wrap stabby lambda arguments with parentheses.";
const MSG_NO_REQUIRE: &str = "Do not wrap stabby lambda arguments with parentheses.";

impl Cop for StabbyLambdaParentheses {
    fn name(&self) -> &'static str {
        "Style/StabbyLambdaParentheses"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["lambda"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let Some((params, msg, has_parens)) = offense(source, node, config) else {
            return;
        };
        report(self, source, params, msg, has_parens, diagnostics, &mut corrections);
    }
}

fn offense<'a>(
    source: &SourceFile,
    node: Node<'a>,
    config: &CopConfig,
) -> Option<(Node<'a>, &'static str, bool)> {
    let params = node.child_by_field_name("parameters")?;
    let has_parens = node_bytes(source, params).starts_with(b"(");
    let msg = match config.get_str("EnforcedStyle", "require_parentheses") {
        "require_parentheses" if !has_parens => MSG_REQUIRE,
        "require_no_parentheses" if has_parens => MSG_NO_REQUIRE,
        _ => return None,
    };
    Some((params, msg, has_parens))
}

fn report(
    cop: &StabbyLambdaParentheses,
    source: &SourceFile,
    params: Node<'_>,
    msg: &str,
    has_parens: bool,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let (line, col) = source.offset_to_line_col(params.start_byte());
    let mut diag = cop.diagnostic(source, line, col, msg.to_string());
    diag.highlight_length = params.end_byte() - params.start_byte();
    diag.corrected = push_replace(
        corrections,
        params.start_byte(),
        params.end_byte(),
        rewrite_params(source, params, has_parens),
        cop.name(),
    );
    diagnostics.push(diag);
}

fn rewrite_params(source: &SourceFile, params: Node<'_>, has_parens: bool) -> String {
    let bytes = node_bytes(source, params);
    if has_parens {
        String::from_utf8_lossy(&bytes[1..bytes.len() - 1]).into_owned()
    } else {
        format!("({})", String::from_utf8_lossy(bytes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        StabbyLambdaParentheses,
        "cops/style/stabby_lambda_parentheses"
    );
}
