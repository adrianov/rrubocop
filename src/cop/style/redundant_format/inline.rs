//! Literal-argument inlining for Style/RedundantFormat: matching format
//! sequences to fully-literal arguments and computing the formatted text.

use tree_sitter::Node;

use crate::cop::shared::node_text;
use crate::parse::source::SourceFile;

use super::format_string::{
    arg_value, float_parse, integer_parse, is_numeric_kind, parse_sequences, quote, render, Seq,
    Value,
};
use super::acceptable_literal;

/// All-fields-literal scan: returns the quoted formatted replacement, or None.
pub(crate) fn inlined(
    source: &SourceFile,
    string_node: Node<'_>,
    string: &str,
    args: &[Node<'_>],
) -> Option<String> {
    let seqs = parse_sequences(string);
    if !inlinable(&seqs) {
        return None;
    }
    let values = collect_values(source, &seqs, args)?;
    if seqs.iter().filter(|s| s.type_char != '%').count() != values.len() {
        return None;
    }
    let formatted = render(string, &seqs, &values)?;
    Some(quote(formatted, string_node, source))
}

/// Reference: `%%` sequences never increment the match counter, so a format
/// string containing one can never reach `sequences.size == count`.
fn inlinable(seqs: &[Seq]) -> bool {
    !seqs.is_empty() && !seqs.iter().any(|s| s.type_char == '%')
}

fn collect_values(
    source: &SourceFile,
    seqs: &[Seq],
    args: &[Node<'_>],
) -> Option<Vec<Option<Value>>> {
    let mut queue: Vec<Node<'_>> = args.to_vec();
    let mut values = Vec::new();
    let mut consumed = vec![false; queue.len()];
    for seq in seqs {
        if seq.type_char == '%' {
            continue;
        }
        let idx = find_argument(source, seq, &mut queue, &mut consumed)?;
        let arg = named_target(seq, queue[idx])?;
        if !matches_type(seq, source, arg) {
            return None;
        }
        values.push(arg_value(source, arg));
    }
    Some(values)
}

/// Named (`%<v>s`/`%{v}`) targets are pair/hash keys; only the pair value is
/// the actual argument being inlined.
fn named_target<'a>(seq: &Seq, arg: Node<'a>) -> Option<Node<'a>> {
    if (seq.template || seq.annotated) && arg.kind() == "pair" {
        arg.child_by_field_name("value")
    } else {
        Some(arg)
    }
}

fn find_argument(
    source: &SourceFile,
    seq: &Seq,
    queue: &mut [Node<'_>],
    consumed: &mut [bool],
) -> Option<usize> {
    if seq.template || seq.annotated {
        find_named(source, seq, queue)
    } else if let Some(n) = seq.arg_number {
        Some(n.checked_sub(1)?)
    } else {
        next_sequential(seq, consumed)
    }
}

fn find_named<'a>(source: &SourceFile, seq: &Seq, queue: &[Node<'a>]) -> Option<usize> {
    let name = seq.name.as_ref()?;
    queue.iter().position(|a| hash_matches(source, *a, name))
}

/// tree-sitter `hash_key_symbol` text may or may not include the leading
/// colon depending on form.
fn hash_matches(source: &SourceFile, arg: Node<'_>, name: &str) -> bool {
    if arg.kind() == "hash" {
        let mut cur = arg.walk();
        arg.named_children(&mut cur)
            .any(|p| pair_matches(source, p, name))
    } else {
        // Bare trailing pairs form parser's implicit hash.
        pair_matches(source, arg, name)
    }
}

fn pair_matches(source: &SourceFile, p: Node<'_>, name: &str) -> bool {
    p.kind() == "pair"
        && p.child_by_field_name("key")
            .map(|k| node_text(source, k).trim_start_matches(':') == name)
            .unwrap_or(false)
}

/// Sequential: `*` width/precision consumes the following arguments first.
fn next_sequential(seq: &Seq, consumed: &mut [bool]) -> Option<usize> {
    let skip = (seq.width_star as usize) + (seq.precision_star as usize);
    let mut seen = 0;
    for i in 0..consumed.len() {
        if consumed[i] {
            continue;
        }
        if seen < skip {
            seen += 1;
            consumed[i] = true;
        } else {
            consumed[i] = true;
            return Some(i);
        }
    }
    None
}

pub(crate) fn matches_type(seq: &Seq, source: &SourceFile, arg: Node<'_>) -> bool {
    if seq.template {
        return acceptable_literal(arg);
    }
    match seq.type_char {
        's' => acceptable_literal(arg),
        'd' | 'i' | 'u' => numeric_accepts(source, arg, |s| integer_parse(s).is_some()),
        'f' => numeric_accepts(source, arg, |s| float_parse(s).is_some()),
        _ => false,
    }
}

fn numeric_accepts(source: &SourceFile, arg: Node<'_>, accepts: impl Fn(&str) -> bool) -> bool {
    is_numeric_kind(arg)
        && arg_value(source, arg)
            .and_then(|v| match v {
                Value::Str(s) => Some(s),
            })
            .is_some_and(|s| accepts(&s))
}
