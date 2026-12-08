//! Schema discovery and unique-index parsing.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::expression::cols_from_expression;

fn walk_schema_candidates(start: &Path) -> Option<PathBuf> {
    let mut cur = PathBuf::from(".");
    for comp in Path::new(start).components() {
        cur.push(comp);
        let candidate = cur.join("db/schema.rb");
        if candidate.is_file() {
            return Some(candidate);
        }
        if let Some(parent) = cur.parent() {
            let c = parent.join("db/schema.rb");
            if c.is_file() {
                return Some(c);
            }
        }
    }
    None
}

fn walk_parents(mut dir: PathBuf) -> Option<PathBuf> {
    loop {
        let candidate = dir.join("db/schema.rb");
        if candidate.is_file() {
            return Some(candidate);
        }
        if !dir.pop() {
            return None;
        }
    }
}

pub(super) fn find_schema(start: &Path) -> Option<PathBuf> {
    let dir = if start.is_file() || start.extension().is_some() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };
    if !dir.exists() {
        return walk_schema_candidates(start);
    }
    walk_parents(dir)
}

fn trim_col(p: &str) -> String {
    p.trim()
        .trim_matches('"')
        .trim_matches('\'')
        .to_string()
}

fn cols_from_bracket(line: &str) -> Option<HashSet<String>> {
    let start = line.find('[')?;
    let end = line[start..].find(']')? + start;
    let cols: HashSet<_> = line[start + 1..end]
        .split(',')
        .map(trim_col)
        .filter(|p| !p.is_empty())
        .collect();
    (!cols.is_empty()).then_some(cols)
}

fn cols_from_t_index(line: &str) -> Option<HashSet<String>> {
    let idx = line.find("t.index ")?;
    let col = trim_col(
        line[idx + "t.index ".len()..]
            .split(',')
            .next()?
            .trim_start_matches(':'),
    );
    (!col.is_empty()).then(|| HashSet::from([col]))
}

fn single_col_after(parts: &[&str], idx: usize) -> Option<HashSet<String>> {
    let col = parts
        .get(idx)?
        .trim_start_matches(':')
        .trim_matches('"')
        .trim_matches('\'');
    (!col.starts_with('[') && !col.is_empty()).then(|| HashSet::from([col.to_string()]))
}

fn cols_from_add_index(line: &str) -> Option<HashSet<String>> {
    let idx = line.find("add_index ")?;
    single_col_after(
        &line[idx + "add_index ".len()..]
            .split(',')
            .map(str::trim)
            .collect::<Vec<_>>(),
        1,
    )
}

pub(super) fn parse_index_columns(line: &str) -> Option<HashSet<String>> {
    cols_from_bracket(line)
        .or_else(|| cols_from_expression(line))
        .or_else(|| cols_from_t_index(line))
        .or_else(|| cols_from_add_index(line))
}

fn is_unique_line(trimmed: &str) -> bool {
    trimmed.contains("unique: true") || trimmed.contains("unique:true")
}

fn table_create(trimmed: &str, table: &str) -> bool {
    trimmed.contains(&format!("\"{table}\"")) || trimmed.contains(&format!("'{table}'"))
}

fn add_index_for(trimmed: &str, table: &str) -> bool {
    trimmed.contains(&format!("add_index \"{table}\""))
        || trimmed.contains(&format!("add_index '{table}'"))
}

fn scan_unique_lines<'a>(
    schema: &'a str,
    table: &str,
    mut visit: impl FnMut(&'a str) -> bool,
) {
    let mut in_table = false;
    for line in schema.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("create_table ") {
            in_table = table_create(trimmed, table);
            continue;
        }
        if in_table && trimmed == "end" {
            in_table = false;
            continue;
        }
        if is_unique_line(trimmed) && (in_table || add_index_for(trimmed, table)) && visit(trimmed)
        {
            return;
        }
    }
}

pub(super) fn unique_indices(schema: &str, table: &str) -> Vec<HashSet<String>> {
    let mut out = Vec::new();
    scan_unique_lines(schema, table, |trimmed| {
        if let Some(cols) = parse_index_columns(trimmed) {
            out.push(cols);
        }
        false
    });
    out
}

/// RuboCop expression indexes: every uniqueness column must appear in the expr.
pub(super) fn expression_covers(schema: &str, table: &str, cols: &HashSet<String>) -> bool {
    let mut covered = false;
    scan_unique_lines(schema, table, |trimmed| {
        if cols_from_expression(trimmed).is_some_and(|expr| cols.iter().all(|c| expr.contains(c)))
        {
            covered = true;
            return true;
        }
        false
    });
    covered
}
