//! FactoryBot/FactoryClassName — pass `class: 'Foo'` instead of the `Foo` constant.

use tree_sitter::Node;

use super::support::{call_args, pair_key_is, report};
use crate::cop::shared::{call_method_name, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct FactoryClassName;

const ALLOWED: &[&str] = &["Hash", "OpenStruct"];

/// RuboCop `const_name`: `::Foo::Bar` is `Foo::Bar`, a non-constant scope is dropped.
fn const_name(source: &SourceFile, node: Node<'_>) -> String {
    let name = node.child_by_field_name("name").unwrap_or(node);
    let name = String::from_utf8_lossy(node_bytes(source, name)).into_owned();
    match node.child_by_field_name("scope") {
        None => name,
        Some(scope) if matches!(scope.kind(), "constant" | "scope_resolution") => {
            format!("{}::{name}", const_name(source, scope))
        }
        Some(_) => format!("::{name}"),
    }
}

/// Constant value of `class:` in `factory :name, class: Const`.
fn class_constant<'a>(source: &SourceFile, node: Node<'a>) -> Option<Node<'a>> {
    let [_, options] = &call_args(node)[..] else {
        return None;
    };
    options.pairs().into_iter().find_map(|pair| {
        let value = pair.child_by_field_name("value")?;
        let constant = matches!(value.kind(), "constant" | "scope_resolution");
        (constant && pair_key_is(source, pair, "class")).then_some(value)
    })
}

impl Cop for FactoryClassName {
    fn name(&self) -> &'static str {
        "FactoryBot/FactoryClassName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &[
            "**/spec/factories.rb",
            "**/spec/factories/**/*.rb",
            "**/test/factories.rb",
            "**/test/factories/**/*.rb",
            "**/features/support/factories/**/*.rb",
        ]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"factory"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        if call_method_name(source, node) != Some(b"factory") {
            return;
        }
        let Some(constant) = class_constant(source, node) else {
            return;
        };
        let name = const_name(source, constant);
        if ALLOWED.contains(&name.as_str()) {
            return;
        }
        let (start, end) = (constant.start_byte(), constant.end_byte());
        let text = String::from_utf8_lossy(node_bytes(source, constant));
        report(
            self,
            source,
            (start, end),
            format!("Pass '{name}' string instead of `{name}` constant."),
            (start, end, format!("'{text}'")),
            &mut corrections,
            diagnostics,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(FactoryClassName, "cops/factory_bot/factory_class_name");
}
