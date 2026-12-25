//! Rails/I18nLazyLookup — lazy (`t('.success')`) vs explicit `t` lookups.

use tree_sitter::Node;

use super::util::{Hit, emit_opt};
use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, node_bytes};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

pub struct I18nLazyLookup;

const MSG: &str = "Use {style} lookup for the text used in controllers.";

mod controller_path;
mod visibility;

fn enforced_style(config: &CopConfig) -> String {
    config.get_str("EnforcedStyle", "lazy").to_string()
}

/// String literal content (plain strings only, interpolated → `None`).
fn string_content<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    if node.kind() != "string" {
        return None;
    }
    let mut cur = node.walk();
    node.children(&mut cur)
        .find(|c| c.kind() == "string_content")
        .and_then(|c| std::str::from_utf8(node_bytes(source, c)).ok())
}

/// Translation key of the first argument: `sym` or plain `str` literals only.
fn lookup_key<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    match node.kind() {
        "simple_symbol" => std::str::from_utf8(node_bytes(source, node).strip_prefix(b":")?).ok(),
        _ => string_content(source, node),
    }
}

/// (class, action name) around the translate call, when inside a public
/// action of a `…Controller` class.
fn controller_and_action<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<(Node<'a>, String)> {
    let action = enclosing_kind(node, "method")?;
    if visibility::node_visibility(source, action) != "public" {
        return None;
    }
    let action_name = method_name_str(source, action)?;
    let class = enclosing_kind(node, "class")?;
    let name = controller_path::class_name_text(source, class)?;
    if !name.ends_with("Controller") {
        return None;
    }
    Some((class, action_name.to_string()))
}

fn method_name_str<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<&'a str> {
    std::str::from_utf8(call_method_name(source, node)?).ok()
}

fn enclosing_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cur = node.parent();
    while let Some(n) = cur {
        if n.kind() == kind {
            return Some(n);
        }
        cur = n.parent();
    }
    None
}

/// `"a.b.c"` → `"c"`.
fn last_key_segment(key: &str) -> &str {
    key.rsplit('.').next().unwrap_or(key)
}

fn scoped_key(source: &SourceFile, node: Node<'_>, key: &str) -> Option<String> {
    let (class, action) = controller_and_action(source, node)?;
    let path = controller_path::controller_path(source, class)?.replace('/', ".");
    Some(format!("{path}.{action}.{}", last_key_segment(key)))
}

fn lazy_offense<'a>(source: &'a SourceFile, node: Node<'a>, key_node: Node<'a>) -> Option<Hit> {
    let key = lookup_key(source, key_node)?;
    if key.starts_with('.') {
        return None;
    }
    let scoped = scoped_key(source, node, key)?;
    if key != scoped {
        return None;
    }
    let unscoped = last_key_segment(key).to_string();
    Some(
        Hit::node(
            key_node,
            MSG.replace("{style}", "lazy"),
        )
        .edit(key_node.start_byte(), key_node.end_byte(), format!("'.{unscoped}'")),
    )
}

fn explicit_offense<'a>(source: &'a SourceFile, node: Node<'a>, key_node: Node<'a>) -> Option<Hit> {
    let key = lookup_key(source, key_node)?;
    if !key.starts_with('.') {
        return None;
    }
    let scoped = scoped_key(source, node, key)?;
    Some(
        Hit::node(
            key_node,
            MSG.replace("{style}", "explicit"),
        )
        .edit(key_node.start_byte(), key_node.end_byte(), format!("'{scoped}'")),
    )
}

fn offense<'a>(source: &'a SourceFile, node: Node<'a>, config: &CopConfig) -> Option<Hit> {
    if call_receiver(node).is_some() {
        return None;
    }
    let key_node = *argument_nodes(node).first()?;
    let hit = match enforced_style(config).as_str() {
        "lazy" => lazy_offense(source, node, key_node),
        "explicit" => explicit_offense(source, node, key_node),
        _ => None,
    };
    hit.map(|hit| {
        let mut hit = hit;
        hit.msg = MSG.replace("{style}", &enforced_style(config));
        hit
    })
}

impl Cop for I18nLazyLookup {
    fn name(&self) -> &'static str {
        "Rails/I18nLazyLookup"
    }

    fn supports_autocorrect(&self) -> bool {
        true
    }

    fn default_include(&self) -> &'static [&'static str] {
        &["**/app/controllers/**/*.rb"]
    }

    fn interested_node_kinds(&self) -> &'static [&'static str] {
        &["call", "command", "command_call"]
    }

    fn interested_call_names(&self) -> &'static [&'static [u8]] {
        &[b"t", b"translate"]
    }

    fn check_node(
        &self,
        source: &SourceFile,
        node: Node<'_>,
        config: &CopConfig,
        diagnostics: &mut Vec<Diagnostic>,
        mut corrections: Option<&mut Vec<Correction>>,
    ) {
        emit_opt(
            self,
            source,
            offense(source, node, config),
            diagnostics,
            &mut corrections,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    crate::cop_fixture_tests!(I18nLazyLookup, "cops/rails/i18n_lazy_lookup");

    fn config_with_style(style: &str) -> CopConfig {
        let mut cfg = CopConfig::default();
        cfg.options
            .insert("EnforcedStyle".into(), serde_yml::Value::from(style));
        cfg
    }

    #[test]
    fn explicit_style_flags_lazy_lookup() {
        let src = concat!(
            "class BooksController < ApplicationController\n",
            "  def create\n",
            "    t('.success')\n",
            "# rrubocop-expect: 3:6 Rails/I18nLazyLookup: Use explicit lookup for the text used in controllers.\n",
            "  end\n",
            "end\n",
        );
        crate::testutil::assert_cop_offenses_full_with_config(
            &I18nLazyLookup,
            src.as_bytes(),
            config_with_style("explicit"),
        );
    }

    #[test]
    fn explicit_style_allows_full_key() {
        let src = concat!(
            "class BooksController < ApplicationController\n",
            "  def create\n",
            "    t('books.create.success')\n",
            "  end\n",
            "end\n",
        );
        crate::testutil::assert_cop_no_offenses_full_with_config(
            &I18nLazyLookup,
            src.as_bytes(),
            config_with_style("explicit"),
        );
    }
}
