//! Sibling-cop options Performance cops read, injected by `ResolvedConfig::cop_config`.

use serde_yml::Value;

use crate::cop::CopConfig;

use super::ResolvedConfig;
use super::resolved_inject::sibling_enabled;

fn sibling_option<'a>(cfg: &'a ResolvedConfig, cop: &str, key: &str) -> Option<&'a Value> {
    cfg.cop_configs.get(cop)?.options.get(key)
}

/// Style/PreferredHashMethods `EnforcedStyle` (when that cop is enabled).
fn hash_methods_style(cfg: &ResolvedConfig) -> Value {
    let enabled = sibling_enabled(&cfg.cop_configs, "Style/PreferredHashMethods");
    Value::from(
        sibling_option(cfg, "Style/PreferredHashMethods", "EnforcedStyle")
            .and_then(Value::as_str)
            .filter(|_| enabled)
            .unwrap_or("short"),
    )
}

/// Style/CollectionMethods preferred name for `detect`.
fn detect_name(cfg: &ResolvedConfig) -> Value {
    Value::from(
        sibling_option(cfg, "Style/CollectionMethods", "PreferredMethods")
            .and_then(|v| v.get("detect"))
            .and_then(Value::as_str)
            .unwrap_or("find"),
    )
}

/// Layout/IndentationWidth `Width`.
fn indentation_width(cfg: &ResolvedConfig) -> Value {
    Value::from(
        sibling_option(cfg, "Layout/IndentationWidth", "Width")
            .and_then(Value::as_u64)
            .unwrap_or(2),
    )
}

pub(crate) fn inject_performance(cfg: &ResolvedConfig, name: &str, config: &mut CopConfig) {
    let (key, value) = match name {
        "Performance/InefficientHashSearch" => {
            ("PreferredHashMethodsEnforcedStyle", hash_methods_style(cfg))
        }
        "Performance/Detect" => ("PreferredDetect", detect_name(cfg)),
        "Performance/RedundantMerge" => ("IndentationWidth", indentation_width(cfg)),
        _ => return,
    };
    config.options.entry(key.to_string()).or_insert(value);
}
