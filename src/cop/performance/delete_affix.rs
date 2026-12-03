//! Shared check for DeletePrefix / DeleteSuffix (`gsub(/\Afoo/, '')`).

use tree_sitter::Node;

use crate::cop::shared::{argument_nodes, call_method_name, call_receiver, method_node, node_text};
use crate::cop::{Cop, CopConfig};
use crate::correction::Correction;
use crate::diagnostic::Diagnostic;
use crate::parse::source::SourceFile;

use super::regex_meta as meta;
use super::util::{Hit, dot, emit_opt, plain_string};

pub const NAMES: &[&[u8]] = &[b"gsub", b"gsub!", b"sub", b"sub!"];

#[derive(Clone, Copy)]
pub enum Side {
    Prefix,
    Suffix,
}

impl Side {
    fn anchored(self, body: &str, safe: bool) -> bool {
        match self {
            Side::Prefix => meta::literal_at_start(body, safe),
            Side::Suffix => meta::literal_at_end(body, safe),
        }
    }

    fn drop_anchor(self, body: &str) -> &str {
        match self {
            Side::Prefix => meta::drop_start_anchor(body),
            Side::Suffix => meta::drop_end_anchor(body),
        }
    }

    fn preferred(self, bang: bool) -> String {
        let base = match self {
            Side::Prefix => "delete_prefix",
            Side::Suffix => "delete_suffix",
        };
        format!("{base}{}", if bang { "!" } else { "" })
    }
}

/// Parts of `recv.gsub(pattern, replace)`.
struct Call<'a> {
    recv: Node<'a>,
    method: &'a [u8],
    selector: Node<'a>,
    pattern: Node<'a>,
    replace: Node<'a>,
}

fn call_parts<'a>(source: &'a SourceFile, node: Node<'a>) -> Option<Call<'a>> {
    let [pattern, replace] = argument_nodes(node)[..] else {
        return None;
    };
    Some(Call {
        recv: call_receiver(node)?,
        method: call_method_name(source, node)?,
        selector: method_node(node)?,
        pattern,
        replace,
    })
}

impl Side {
    /// Regex body when the call just deletes an anchored literal.
    fn deleted(self, source: &SourceFile, call: &Call<'_>, config: &CopConfig) -> Option<String> {
        let body = meta::literal_regex_body(source, call.pattern)?;
        (plain_string(source, call.replace).is_some_and(|s| s.is_empty())
            && self.anchored(&body, meta::safe_multiline(config)))
        .then_some(body)
    }

    /// `(good method name, corrected source)`.
    fn fixed(self, source: &SourceFile, node: Node<'_>, call: &Call<'_>, body: &str) -> (String, String) {
        let good = self.preferred(call.method.ends_with(b"!"));
        let literal = meta::to_string_literal(&meta::interpret_string_escapes(self.drop_anchor(body)));
        let recv = node_text(source, call.recv);
        (good.clone(), format!("{recv}{}{good}({literal})", dot(source, node)))
    }
}

fn offense(side: Side, source: &SourceFile, node: Node<'_>, config: &CopConfig) -> Option<Hit> {
    let call = call_parts(source, node)?;
    let body = side.deleted(source, &call, config)?;
    let (good, fixed) = side.fixed(source, node, &call, &body);
    let msg = format!("Use `{good}` instead of `{}`.", String::from_utf8_lossy(call.method));
    let (start, end) = (call.selector.start_byte(), call.selector.end_byte());
    Some(Hit::new(start, end, msg).edit(node.start_byte(), node.end_byte(), fixed))
}

pub fn check(
    cop: &dyn Cop,
    side: Side,
    source: &SourceFile,
    node: Node<'_>,
    config: &CopConfig,
    diagnostics: &mut Vec<Diagnostic>,
    corrections: &mut Option<&mut Vec<Correction>>,
) {
    if config.get_f64("TargetRubyVersion", 2.7) >= 2.5 {
        emit_opt(cop, source, offense(side, source, node, config), diagnostics, corrections);
    }
}
