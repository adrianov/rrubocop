//! Rails/MigrationClassName — migration class name must match its file name.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::node_bytes;
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct MigrationClassName;

const MSG: &str = "Replace with `{name}` that matches the file name.";

fn text_of<'a>(source: &'a SourceFile, node: Node<'a>) -> &'a str {
    std::str::from_utf8(node_bytes(source, node)).unwrap_or("")
}

/// Scope-chain root segment: `Foo::Bar` → `Foo`, `::Foo::Bar` → `Foo`.
/// The reference only accepts nil- or cbase-rooted chains, so a nested
/// `Foo::ActiveRecord::Migration` resolves to `Foo` (not accepted).
fn scope_root<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    let mut cur = node;
    loop {
        if cur.kind() != "scope_resolution" {
            return None;
        }
        match cur.child_by_field_name("scope") {
            Some(s) if s.kind() == "scope_resolution" => cur = s,
            Some(s) if s.kind() == "constant" => return Some(text_of(source, s)),
            // Cbase (`::ActiveRecord`) or an unnamed scope prefix: root is
            // this chain's own name.
            _ => return Some(text_of(source, cur.child_by_field_name("name")?)),
        }
    }
}

/// `ActiveRecord::Migration[7.0]` superclass element reference.
fn is_migration_superclass<'a>(source: &'a SourceFile, superclass: Node<'a>) -> bool {
    let mut cur = superclass.walk();
    let Some(base) = superclass.children(&mut cur).find(|c| c.is_named()) else {
        return false;
    };
    if base.kind() != "element_reference" {
        return false;
    }
    is_migration_element_ref(source, base)
}

/// Non-object children of an element reference (the bracketed arguments).
fn element_ref_args<'a>(base: Node<'a>, object: Node<'_>) -> Vec<Node<'a>> {
    let mut ref_cur = base.walk();
    base.children(&mut ref_cur)
        .filter(|c| c.is_named() && c.id() != object.id())
        .collect()
}

/// `ActiveRecord::Migration[7.0]` element reference: exactly one float version.
fn is_migration_element_ref(source: &SourceFile, base: Node<'_>) -> bool {
    let Some(object) = base.child_by_field_name("object") else {
        return false;
    };
    if object.kind() != "scope_resolution" {
        return false;
    }
    let Some(name) = object.child_by_field_name("name") else {
        return false;
    };
    if text_of(source, name) != "Migration" || scope_root(source, object) != Some("ActiveRecord") {
        return false;
    }
    let args = element_ref_args(base, object);
    args.len() == 1 && args[0].kind() == "float"
}

/// `db/migrate/20220224111111_create_users.rb` → `CreateUsers`.
fn camelized_basename(file_path: &str) -> String {
    let basename = file_path.rsplit('/').next().unwrap_or(file_path);
    let basename = basename.strip_suffix(".rb").unwrap_or(basename);
    // Engine-owned migrations carry a gem suffix: `add_blobs.active_storage`
    // (the reference strips from the first dot to the end).
    let basename = match basename.find('.') {
        Some(idx) => &basename[..idx],
        None => basename,
    };
    let stem = stem_after_timestamp(basename);
    stem.split('_')
        .map(capitalize)
        .collect::<Vec<_>>()
        .join("")
}

fn stem_after_timestamp(basename: &str) -> &str {
    let digits: usize = basename
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .count();
    if digits > 0 && basename[digits..].starts_with('_') {
        &basename[digits + 1..]
    } else {
        basename
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => {
            first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
        }
        None => String::new(),
    }
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Hit> {
    let superclass = node.child_by_field_name("superclass")?;
    let name_node = node.child_by_field_name("name")?;
    if !is_migration_superclass(source, superclass) || name_node.kind() != "constant" {
        return None;
    }
    stale_class_hit(source, name_node)
}

/// Hit when the declared class name no longer matches the file-derived name.
fn stale_class_hit(source: &SourceFile, name_node: Node<'_>) -> Option<Hit> {
    let camelized = camelized_basename(source.path_str());
    if text_of(source, name_node).eq_ignore_ascii_case(&camelized) {
        return None;
    }
    let msg = MSG.replace("{name}", &camelized);
    Some(
        Hit::new(name_node.start_byte(), name_node.end_byte(), msg)
            .edit(name_node.start_byte(), name_node.end_byte(), camelized),
    )
}

impl Cop for MigrationClassName {
    fn name(&self) -> &'static str {
        "Rails/MigrationClassName"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["db/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["class"]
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
    crate::cop_fixture_tests!(MigrationClassName, "cops/rails/migration_class_name");

    fn migration_src(filename: &str, class: &str) -> String {
        format!("# rrubocop-filename: {filename}\nclass {class} < ActiveRecord::Migration[7.0]\nend\n")
    }

    fn expected(filename: &str, class: &str, camelized: &str) -> String {
        format!(
            "# rrubocop-filename: {filename}\nclass {class} < ActiveRecord::Migration[7.0]\n# rrubocop-expect: 1:6 Rails/MigrationClassName: Replace with `{camelized}` that matches the file name.\nend\n"
        )
    }

    #[test]
    fn gem_suffix_filename() {
        assert_cop_offenses_full_with_config(&MigrationClassName, expected(
            "db/migrate/20220101000000_add_blobs.active_storage.rb",
            "Wrong",
            "AddBlobs",
        ).as_bytes(), CopConfig::default());
    }

    #[test]
    fn post_migrate_dir() {
        assert_cop_offenses_full_with_config(&MigrationClassName, expected(
            "db/post_migrate/20230101000000_backfill_names.rb",
            "OtherName",
            "BackfillNames",
        ).as_bytes(), CopConfig::default());
    }

    #[test]
    fn no_timestamp_basename() {
        let src = migration_src("db/migrate/patch_tables.rb", "PatchTables");
        assert_cop_no_offenses_full_with_config(&MigrationClassName, src.as_bytes(), CopConfig::default());
    }

    use crate::testutil::{assert_cop_no_offenses_full_with_config, assert_cop_offenses_full_with_config};
}
