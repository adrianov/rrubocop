//! Sequence rendering for Style/RedundantFormat.

use super::parse::{Seq, Value};
use super::values::{float_parse, integer_parse};

pub(crate) fn render(string: &str, seqs: &[Seq], values: &[Option<Value>]) -> Option<String> {
    let mut out = String::new();
    let mut pos = 0;
    let mut vi = 0;
    for seq in seqs {
        out.push_str(&string[pos..seq.start]);
        out.push_str(&seq_text(seq, values, &mut vi)?);
        pos = seq.end;
    }
    out.push_str(&string[pos.min(string.len())..]);
    Some(out)
}

/// `%%` renders a literal percent; other sequences consume one value.
fn seq_text(seq: &Seq, values: &[Option<Value>], vi: &mut usize) -> Option<String> {
    if seq.type_char == '%' {
        return Some("%".to_string());
    }
    let v = values.get(*vi)?.clone()?;
    *vi += 1;
    let Value::Str(s) = v;
    render_seq(seq, &s)
}

pub(crate) fn render_seq(seq: &Seq, v: &str) -> Option<String> {
    let core = render_core(seq, v)?;
    Some(pad_core(seq, core))
}

fn render_core(seq: &Seq, v: &str) -> Option<String> {
    match seq.type_char {
        's' => Some(str_core(seq, v)),
        'd' | 'i' | 'u' => Some(int_core(seq, v)),
        'f' => Some(float_core(seq, v)),
        _ => None,
    }
}

fn str_core(seq: &Seq, v: &str) -> String {
    let mut s = v.to_string();
    if let Some(p) = seq.precision {
        s.truncate(p);
    }
    s
}

fn int_core(seq: &Seq, v: &str) -> String {
    let n = match integer_parse(v.trim()) {
        Some(n) => n,
        None => return v.to_string(),
    };
    let mut s = n.abs().to_string();
    if let Some(p) = seq.precision {
        while s.len() < p {
            s.insert(0, '0');
        }
    }
    if n < 0 {
        s.insert(0, '-');
    } else if seq.flags.contains('+') {
        s.insert(0, '+');
    }
    s
}

fn float_core(seq: &Seq, v: &str) -> String {
    let f = float_parse(v);
    let Some(f) = f else {
        return v.to_string();
    };
    let p = seq.precision.unwrap_or(6);
    format!("{:.*}", p, f)
}

fn pad_core(seq: &Seq, mut core: String) -> String {
    let width = seq.width.unwrap_or(0);
    if core.chars().count() >= width {
        return core;
    }
    if seq.flags.contains('-') {
        while core.chars().count() < width {
            core.push(' ');
        }
        return core;
    }
    if seq.flags.contains('0') && seq.type_char != 's' {
        pad_zeros(&mut core, width);
        return core;
    }
    let pad = width - core.chars().count();
    core = format!("{}{}", " ".repeat(pad), core);
    core
}

fn pad_zeros(core: &mut String, width: usize) {
    let sign = if core.starts_with('-') || core.starts_with('+') {
        core[0..1].to_string()
    } else {
        String::new()
    };
    let body = core[sign.len()..].to_string();
    let zeros = "0".repeat(width - sign.chars().count() - body.chars().count());
    *core = format!("{sign}{zeros}{body}");
}

