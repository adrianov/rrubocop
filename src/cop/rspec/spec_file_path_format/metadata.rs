//! IgnoreMetadata matching for RSpec/SpecFilePathFormat.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::cop::shared::node_bytes;
use crate::cop::CopConfig;
use crate::parse::source::SourceFile;

pub(super) fn ignore_metadata(
    source: &SourceFile,
    args: &[Node<'_>],
    config: &CopConfig,
) -> bool {
    let ignore = ignore_metadata_map(config);
    args.iter().any(|arg| {
        metadata_kv(source, *arg).any(|(k, v)| {
            ignore
                .get(&k)
                .is_some_and(|vals| vals.iter().any(|want| want == &v))
        })
    })
}

fn ignore_metadata_map(config: &CopConfig) -> HashMap<String, Vec<String>> {
    let Some(serde_yml::Value::Mapping(m)) = config.options.get("IgnoreMetadata") else {
        return HashMap::from([("type".into(), vec!["routing".into()])]);
    };
    m.iter()
        .filter_map(|(k, v)| Some((k.as_str()?.to_string(), yaml_strings(v)?)))
        .collect()
}

fn yaml_strings(v: &serde_yml::Value) -> Option<Vec<String>> {
    match v {
        serde_yml::Value::Sequence(items) => Some(
            items
                .iter()
                .filter_map(|i| i.as_str().map(str::to_string))
                .collect(),
        ),
        serde_yml::Value::String(s) => Some(vec![s.clone()]),
        _ => None,
    }
}

fn metadata_kv<'a>(
    source: &'a SourceFile,
    node: Node<'a>,
) -> Box<dyn Iterator<Item = (String, String)> + 'a> {
    match node.kind() {
        "pair" => Box::new(pair_sym_sym(source, node).into_iter()),
        "hash" | "bare_hash" => {
            let mut cur = node.walk();
            Box::new(
                node.named_children(&mut cur)
                    .filter_map(|c| pair_sym_sym(source, c))
                    .collect::<Vec<_>>()
                    .into_iter(),
            )
        }
        _ => Box::new(std::iter::empty()),
    }
}

fn pair_sym_sym(source: &SourceFile, node: Node<'_>) -> Option<(String, String)> {
    if node.kind() != "pair" {
        return None;
    }
    Some((
        sym_name(source, node.child_by_field_name("key")?)?,
        sym_name(source, node.child_by_field_name("value")?)?,
    ))
}

fn sym_name(source: &SourceFile, node: Node<'_>) -> Option<String> {
    std::str::from_utf8(node_bytes(source, node))
        .ok()
        .map(|s| s.trim_start_matches(':').trim_end_matches(':').to_string())
}
