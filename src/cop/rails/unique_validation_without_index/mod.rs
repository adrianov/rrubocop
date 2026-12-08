//! Rails/UniqueValidationWithoutIndex — uniqueness validations need a unique DB index.

mod columns;
mod expression;
mod relation;
mod schema;

use std::path::Path;

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{call_method_name, call_receiver};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use columns::{column_names, has_condition, table_name_from_class, uniqueness_part};
use schema::{expression_covers, find_schema, unique_indices};

pub struct UniqueValidationWithoutIndex;

const MSG: &str = "Uniqueness validation should have a unique index on the database column.";

fn validates_call(source: &SourceFile, node: Node<'_>) -> bool {
    call_method_name(source, node) == Some(b"validates") && call_receiver(node).is_none()
}

fn schema_has_table(schema: &str, table: &str) -> bool {
    schema.contains(&format!("create_table \"{table}\""))
        || schema.contains(&format!("create_table '{table}'"))
}

fn missing_index(source: &SourceFile, node: Node<'_>, uniq: Node<'_>) -> bool {
    let Some(path) = find_schema(Path::new(source.path_str())) else {
        return false;
    };
    let Ok(schema) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some(table) = table_name_from_class(source, node) else {
        return false;
    };
    // RuboCop skips when the inferred table is absent from schema.rb.
    if !schema_has_table(&schema, &table) {
        return false;
    }
    let Some(cols) = column_names(source, node, uniq) else {
        return false;
    };
    if unique_indices(&schema, &table).iter().any(|idx| idx == &cols) {
        return false;
    }
    !expression_covers(&schema, &table, &cols)
}

fn offense(source: &SourceFile, node: Node<'_>) -> Option<Hit> {
    if !validates_call(source, node) {
        return None;
    }
    let uniq = uniqueness_part(source, node)?;
    if matches!(uniq.kind(), "false" | "nil") || has_condition(source, node, uniq) {
        return None;
    }
    missing_index(source, node, uniq).then(|| Hit::node(node, MSG.to_string()))
}

impl Cop for UniqueValidationWithoutIndex {
    fn name(&self) -> &'static str {
        "Rails/UniqueValidationWithoutIndex"
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"validates"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        _config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(
        UniqueValidationWithoutIndex,
        "cops/rails/unique_validation_without_index"
    );
}
