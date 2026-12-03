//! Old-style validates_*_of macros.

const TYPES: &[&str] = &[
    "acceptance",
    "comparison",
    "confirmation",
    "exclusion",
    "format",
    "inclusion",
    "length",
    "numericality",
    "presence",
    "absence",
    "size",
    "uniqueness",
];

pub(super) fn validate_type(method: &str) -> &str {
    let t = method
        .strip_prefix("validates_")
        .and_then(|s| s.strip_suffix("_of"))
        .unwrap_or(method);
    if t == "size" { "length" } else { t }
}

pub(super) fn preferred(method: &str) -> String {
    let t = validate_type(method);
    format!("validates :column, {t}: value")
}

pub(super) fn is_old_macro(method: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(method) else {
        return false;
    };
    s.starts_with("validates_")
        && s.ends_with("_of")
        && TYPES.iter().any(|t| s == format!("validates_{t}_of"))
}
