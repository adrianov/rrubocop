//! Configured redundant-argument defaults for RedundantArgument.

use crate::cop::CopConfig;

use super::literals::ruby_inspect_str;

/// Reference default `Methods` table: method → redundant argument value.
pub(super) const DEFAULT_METHODS: [(&[u8], DefaultArg); 7] = [
    (b"join", DefaultArg::Str("")),
    (b"sum", DefaultArg::Int(0)),
    (b"exit", DefaultArg::Bool(true)),
    (b"exit!", DefaultArg::Bool(false)),
    (b"split", DefaultArg::Str(" ")),
    (b"chomp", DefaultArg::Str("\n")),
    (b"chomp!", DefaultArg::Str("\n")),
];

#[derive(Clone, Copy, PartialEq)]
pub(super) enum DefaultArg {
    Str(&'static str),
    Int(i64),
    Bool(bool),
}

impl DefaultArg {
    fn inspect(&self) -> String {
        match self {
            DefaultArg::Str(s) => ruby_inspect_str(s),
            DefaultArg::Int(i) => i.to_string(),
            DefaultArg::Bool(b) => b.to_string(),
        }
    }
}

pub(super) enum ConfiguredArg {
    Default(DefaultArg),
    Custom(YamlValue),
}

impl ConfiguredArg {
    pub(super) fn inspect(&self) -> String {
        match self {
            ConfiguredArg::Default(a) => a.inspect(),
            ConfiguredArg::Custom(v) => v.inspect(),
        }
    }
    pub(super) fn value(&self) -> Value {
        match self {
            ConfiguredArg::Default(a) => match a {
                DefaultArg::Str(s) => Value::Str((*s).to_string()),
                DefaultArg::Int(i) => Value::Int(*i),
                DefaultArg::Bool(b) => Value::Bool(*b),
            },
            ConfiguredArg::Custom(v) => v.value(),
        }
    }
}

use super::literals::Value;

pub(super) enum YamlValue {
    Str(String),
    Int(i64),
    Bool(bool),
    Other(String),
}

impl YamlValue {
    fn inspect(&self) -> String {
        match self {
            YamlValue::Str(s) => ruby_inspect_str(s),
            YamlValue::Int(i) => i.to_string(),
            YamlValue::Bool(b) => b.to_string(),
            YamlValue::Other(o) => o.clone(),
        }
    }
    fn value(&self) -> Value {
        match self {
            YamlValue::Str(s) => Value::Str(s.clone()),
            YamlValue::Int(i) => Value::Int(*i),
            YamlValue::Bool(b) => Value::Bool(*b),
            YamlValue::Other(_) => Value::Other,
        }
    }
}

pub(super) fn configured_arg(name: &[u8], config: &CopConfig) -> Option<ConfiguredArg> {
    // user config deep-merges over the defaults
    if let Some(v) = config.options.get("Methods") {
        if let Some(methods) = v.as_mapping() {
            for (k, val) in methods.iter() {
                let key = k.as_str().unwrap_or_default();
                if key.as_bytes() == name {
                    return Some(configured_from_yaml(val));
                }
            }
        }
    }
    DEFAULT_METHODS
        .iter()
        .find(|(m, _)| *m == name)
        .map(|(_, a)| ConfiguredArg::Default(*a))
}

fn configured_from_yaml(v: &serde_yml::Value) -> ConfiguredArg {
    let custom = match v {
        serde_yml::Value::String(s) => YamlValue::Str(s.clone()),
        serde_yml::Value::Number(n) => n
            .as_i64()
            .map(YamlValue::Int)
            .unwrap_or(YamlValue::Other(n.to_string())),
        serde_yml::Value::Bool(b) => YamlValue::Bool(*b),
        other => YamlValue::Other(format!("{other:?}")),
    };
    ConfiguredArg::Custom(custom)
}
