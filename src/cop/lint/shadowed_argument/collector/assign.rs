//! Assignment event collection for Lint/ShadowedArgument.

use std::collections::HashSet;

use tree_sitter::Node;

use super::super::{Event, Kind};

impl<'a> super::Collector<'a> {
    pub(super) fn collect_assign(&mut self, node: Node<'_>, shadow: &mut HashSet<String>, op: bool) {
        let left = node.child_by_field_name("left");
        let big = (node.start_byte(), node.end_byte());
        let in_branch = super::parent_is_branch(node, self.scope_id);
        let targets = self.assignment_targets(left, shadow);
        let hits = self.tracked_hits(&targets, shadow);
        self.push_writes(hits, big, op, in_branch);
        if let Some(r) = node.child_by_field_name("right") {
            self.walk(r, shadow);
        }
    }

    /// Reassignment targets: single identifier, destructuring list, or an
    /// arbitrary expression walked for its reads.
    fn assignment_targets(
        &mut self,
        left: Option<Node<'_>>,
        shadow: &mut HashSet<String>,
    ) -> Vec<(usize, usize)> {
        let mut targets = Vec::new();
        match left {
            Some(l) if l.kind() == "identifier" => targets.push((l.start_byte(), l.end_byte())),
            Some(l) if l.kind() == "left_assignment_list" => {
                targets.extend(super::list_targets(l));
            }
            Some(l) => self.walk(l, shadow),
            None => {}
        }
        targets
    }

    fn tracked_hits(
        &self,
        targets: &[(usize, usize)],
        shadow: &HashSet<String>,
    ) -> Vec<(String, (usize, usize))> {
        let mut hits = Vec::new();
        for (start, end) in targets {
            let text = &self.source.as_bytes()[*start..*end];
            if let Ok(name) = std::str::from_utf8(text)
                && self.is_tracked(name, shadow)
            {
                hits.push((name.to_string(), (*start, *end)));
            }
        }
        hits
    }

    fn push_writes(
        &mut self,
        hits: Vec<(String, (usize, usize))>,
        big: (usize, usize),
        op: bool,
        in_branch: bool,
    ) {
        for (name, span) in hits {
            self.events.push(Event {
                byte: span.0,
                name: name.clone(),
                kind: Kind::Write {
                    target: span,
                    big,
                    op,
                    in_branch,
                },
            });
            // Shorthand assignments (`a += 1`) read the argument: that use
            // vetoes any later reassignment (probed against the reference).
            if op {
                self.events.push(Event {
                    byte: span.0,
                    name,
                    kind: Kind::Read { implicit: false },
                });
            }
        }
    }
}
