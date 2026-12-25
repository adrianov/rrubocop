//! Read-event collection for Lint/ShadowedArgument: identifier reads,
//! bare-`super` argument references and `{x:}` shorthand pair reads.

use std::collections::HashSet;

use tree_sitter::Node;

use super::super::{Event, Kind, PARAM_CONTAINERS};

impl<'a> super::Collector<'a> {
    pub(super) fn push_read(&mut self, byte: usize, name: String, implicit: bool) {
        self.events.push(Event {
            byte,
            name,
            kind: Kind::Read { implicit },
        });
    }

    pub(super) fn collect_super(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        // `super(x)` with forwarded expressions is walked normally.
        let has_args = node
            .parent()
            .filter(|p| p.kind() == "call")
            .and_then(|p| p.child_by_field_name("arguments"))
            .is_some_and(|args| args.named_child_count() > 0);
        if has_args || !self.method_scope {
            self.walk_children(node, shadow);
            return;
        }
        // bare `super` / `super()` references every method argument
        for arg in self.args {
            self.push_read(node.start_byte(), arg.name.clone(), true);
        }
    }

    pub(super) fn collect_identifier(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        let parent = node.parent();
        if parent.is_some_and(|p| p.child_by_field_name("method") == Some(node))
            || parent.is_some_and(|p| {
                PARAM_CONTAINERS.contains(&p.kind())
                    || p.child_by_field_name("variable") == Some(node)
            })
        {
            return;
        }
        let name = super::node_text_of(self.source, node);
        if self.is_tracked(&name, shadow) {
            self.push_read(node.start_byte(), name, false);
        }
    }

    pub(super) fn collect_shorthand_pair(&mut self, node: Node<'_>, shadow: &mut HashSet<String>) {
        if node.child_by_field_name("value").is_some() {
            self.walk_children(node, shadow);
            return;
        }
        let Some(key) = node.child_by_field_name("key") else {
            return;
        };
        if key.kind() != "hash_key_symbol" {
            return;
        }
        let name = super::node_text_of(self.source, key);
        if self.is_tracked(&name, shadow) {
            self.events.push(Event {
                byte: key.start_byte(),
                name,
                kind: Kind::Read { implicit: false },
            });
        }
    }
}
