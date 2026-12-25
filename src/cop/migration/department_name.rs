//! Migration/DepartmentName — cop names in `rubocop:disable` comments need a department.

use regex::Regex;
use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

const MSG: &str = "Department name is missing.";

/// `# rubocop: disable ...` / `enable` / `todo` prefix; capture 1 = prefix length.
const DISABLE_COMMENT_FORMAT: &str = r"\A(# *rubocop *: *((dis|en)able|todo) +)(.*)";

/// Valid bare-ish token: `Department/CopName` or `all`.
const CONTENT_TOKEN: &str = r"\A(?:[A-Za-z]+/[A-Za-z]+|all)\z";

/// RuboCop core + bundled departments (Registry#department? equivalent).
const DEPARTMENTS: [&str; 21] = [
    "Bundler",
    "Capybara",
    "FactoryBot",
    "Gemspec",
    "GraphQL",
    "Layout",
    "Lint",
    "Metrics",
    "Migration",
    "Naming",
    "Performance",
    "Rake",
    "RSpec",
    "Rails",
    "RSpecRails",
    "Security",
    "Style",
    "ThreadSafety",
    "Sequel",
    "Minitest",
    "Chewy",
];

/// Renamed cops (rubocop `config/obsoletion.yml`): bare name -> new qualified name.
/// Mirrors `qualified_legacy_cop_name` (first bare-part match wins).
const LEGACY_COP_NAMES: [(&str, &str); 50] = [
    ("AlignArguments", "Layout/ArgumentAlignment"),
    ("AlignArray", "Layout/ArrayAlignment"),
    ("AlignHash", "Layout/HashAlignment"),
    ("AlignParameters", "Layout/ParameterAlignment"),
    ("IndentArray", "Layout/FirstArrayElementIndentation"),
    ("IndentAssignment", "Layout/AssignmentIndentation"),
    ("IndentFirstArgument", "Layout/FirstArgumentIndentation"),
    ("IndentFirstArrayElement", "Layout/FirstArrayElementIndentation"),
    ("IndentFirstHashElement", "Layout/FirstHashElementIndentation"),
    ("IndentFirstParameter", "Layout/FirstParameterIndentation"),
    ("IndentHash", "Layout/FirstHashElementIndentation"),
    ("IndentHeredoc", "Layout/HeredocIndentation"),
    ("LeadingBlankLines", "Layout/LeadingEmptyLines"),
    ("Tab", "Layout/IndentationStyle"),
    ("TrailingBlankLines", "Layout/TrailingEmptyLines"),
    ("BlockAlignment", "Layout/BlockAlignment"),
    ("DefEndAlignment", "Layout/DefEndAlignment"),
    ("DuplicatedKey", "Lint/DuplicateHashKey"),
    ("EndAlignment", "Layout/EndAlignment"),
    ("EndInMethod", "Style/EndBlock"),
    ("Eval", "Security/Eval"),
    ("HandleExceptions", "Lint/SuppressedException"),
    ("MultipleCompare", "Lint/MultipleComparison"),
    ("StringConversionInInterpolation", "Lint/RedundantStringCoercion"),
    ("UnneededCopDisableDirective", "Lint/RedundantCopDisableDirective"),
    ("UnneededCopEnableDirective", "Lint/RedundantCopEnableDirective"),
    ("UnneededRequireStatement", "Lint/RedundantRequireStatement"),
    ("UnneededSplatExpansion", "Lint/RedundantSplatExpansion"),
    ("LineLength", "Layout/LineLength"),
    ("PredicateName", "Naming/PredicatePrefix"),
    (
        "UncommunicativeBlockParamName",
        "Naming/BlockParameterName",
    ),
    (
        "UncommunicativeMethodParamName",
        "Naming/MethodParameterName",
    ),
    ("AccessorMethodName", "Naming/AccessorMethodName"),
    ("AsciiIdentifiers", "Naming/AsciiIdentifiers"),
    ("ClassAndModuleCamelCase", "Naming/ClassAndModuleCamelCase"),
    ("ConstantName", "Naming/ConstantName"),
    ("DeprecatedHashMethods", "Style/PreferredHashMethods"),
    ("FileName", "Naming/FileName"),
    ("FlipFlop", "Lint/FlipFlop"),
    ("MethodCallParentheses", "Style/MethodCallWithoutArgsParentheses"),
    ("MethodName", "Naming/MethodName"),
    ("OpMethod", "Naming/BinaryOperatorParameterName"),
    ("SingleSpaceBeforeFirstArg", "Layout/SpaceBeforeFirstArg"),
    ("UnneededCapitalW", "Style/RedundantCapitalW"),
    ("UnneededCondition", "Style/RedundantCondition"),
    ("UnneededInterpolation", "Style/RedundantInterpolation"),
    ("UnneededPercentQ", "Style/RedundantPercentQ"),
    ("UnneededSort", "Style/RedundantSort"),
    ("VariableName", "Naming/VariableName"),
    ("VariableNumber", "Naming/VariableNumber"),
];

pub struct DepartmentName;

impl Cop for DepartmentName {
    fn name(&self) -> &'static str {
        "Migration/DepartmentName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn uses_source_phase(&self) -> bool {
        true
    }

    fn check_source(
        &self,
        source: &SourceFile,
        tree: &tree_sitter::Tree,
        _code_map: &crate::parse::codemap::CodeMap,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        let (prefix, token, scan) = comment_regexes();
        for comment in crate::cop::shared::collect_comments(tree.root_node()) {
            scan_disable_comment(
                self,
                source,
                comment,
                &prefix,
                &token,
                &scan,
                diagnostics,
                &mut corrections,
            );
        }
    }
}

/// Compiled once per source scan instead of per comment.
fn comment_regexes() -> (Regex, Regex, Regex) {
    (
        Regex::new(DISABLE_COMMENT_FORMAT).unwrap(),
        Regex::new(CONTENT_TOKEN).unwrap(),
        Regex::new(r"[^,]+|\W+").unwrap(),
    )
}

fn scan_disable_comment(
    cop: &DepartmentName,
    source: &SourceFile,
    comment: Node<'_>,
    prefix: &Regex,
    token: &Regex,
    scan: &Regex,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let text = String::from_utf8_lossy(node_bytes(source, comment));
    let Some(caps) = prefix.captures(&text) else {
        return;
    };
    let prefix_len = caps.get(1).map(|m| m.end()).unwrap_or(0);
    let body = caps.get(4).map(|m| m.as_str()).unwrap_or("");
    check_comment_tokens(
        cop,
        source,
        comment,
        prefix_len,
        body,
        token,
        scan,
        diagnostics,
        corrections,
    );
}

#[allow(clippy::too_many_arguments)]
fn check_comment_tokens(
    cop: &DepartmentName,
    source: &SourceFile,
    comment: Node<'_>,
    prefix_len: usize,
    body: &str,
    token: &Regex,
    scan: &Regex,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let mut offset = prefix_len;
    for name in scan.find_iter(body) {
        let raw = name.as_str();
        let trimmed = raw.trim();
        if !valid_content_token(trimmed, token) {
            check_cop_name(cop, source, comment, offset, trimmed, diagnostics, corrections);
        }
        if contains_unexpected_char(raw) {
            break;
        }
        offset += raw.len();
    }
}

fn valid_content_token(name: &str, token: &Regex) -> bool {
    name.chars().any(|c| !c.is_alphanumeric() && c != '_')
        || token.is_match(name)
        || DEPARTMENTS.contains(&name)
}

fn contains_unexpected_char(name: &str) -> bool {
    name.chars()
        .any(|c| !(c.is_ascii_alphabetic() || c == '/' || c == ',' || c == ' '))
}

fn check_cop_name(
    cop: &DepartmentName,
    source: &SourceFile,
    comment: Node<'_>,
    offset: usize,
    name: &str,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    let start = comment.start_byte() + offset;
    let end = start + name.len();
    let (line, column) = source.offset_to_line_col(start);
    let mut diag = cop.diagnostic(source, line, column, MSG.to_string());
    if let Some(qualified) = qualified_cop_name(name) {
        if crate::cop::shared::push_replace(corrections, start, end, qualified, cop.name()) {
            diag.corrected = true;
        }
    }
    diagnostics.push(diag);
}

/// Registry lookup + legacy fallback. Unresolvable names stay unqualified (RuboCop
/// replaces them with themselves — a no-op), so `None` here means no correction.
fn qualified_cop_name(name: &str) -> Option<&'static str> {
    LEGACY_COP_NAMES
        .iter()
        .find(|(bare, _)| *bare == name)
        .map(|(_, qualified)| *qualified)
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(DepartmentName, "cops/migration/department_name");
}
