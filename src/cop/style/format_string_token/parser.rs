//! `%`-sequence parsing sweep for Style/FormatStringToken.

use super::cursor::{Cursor, Seq};

/// Parse one `%` sequence starting at `i`; returns (seq, next_pos).
pub(super) fn try_seq(src: &[u8], i: usize) -> Option<(Seq, usize)> {
    if src[i..].len() < 2 {
        return None;
    }
    if src[i + 1] == b'%' {
        return Some((literal_percent(src, i), i + 2));
    }
    let mut base = Cursor::new(src, i + 1);
    let flags = base.flags();
    parse_variants(src, i, base.pos(), &flags)
}

/// `%%` literal.
fn literal_percent(src: &[u8], i: usize) -> Seq {
    built(src, i, i + 2, String::new(), String::new(), String::new(), None, b'%')
}

/// Arm sweep: (A) width? precision? name? type, (B) width? name precision? type,
/// (C) name more_flags* width? precision? type, (D) width? precision? template_name.
fn parse_variants(src: &[u8], i: usize, base_pos: usize, flags: &str) -> Option<(Seq, usize)> {
    variant_a(src, i, base_pos, flags)
        .or_else(|| variant_b(src, i, base_pos, flags))
        .or_else(|| variant_c(src, i, base_pos, flags))
        .or_else(|| variant_d(src, i, base_pos, flags))
}

/// A: width? precision? name? type
fn variant_a(src: &[u8], i: usize, base_pos: usize, flags: &str) -> Option<(Seq, usize)> {
    let mut c = Cursor::new(src, base_pos);
    let (width, precision, name) = (
        c.number_or_empty(),
        c.precision_or_empty(),
        c.name_or_empty(),
    );
    let t = c.type_char()?;
    Some((
        built(src, i, c.pos(), flags.to_string(), width, precision, (!name.is_empty()).then_some(name), t),
        c.pos(),
    ))
}

/// B: width? name precision? type
fn variant_b(src: &[u8], i: usize, base_pos: usize, flags: &str) -> Option<(Seq, usize)> {
    let mut c = Cursor::new(src, base_pos);
    let (width, name, precision) = (
        c.number_or_empty(),
        c.name_or_empty(),
        c.precision_or_empty(),
    );
    let t = c.type_char()?;
    Some((
        built(src, i, c.pos(), flags.to_string(), width, precision, (!name.is_empty()).then_some(name), t),
        c.pos(),
    ))
}

/// C: name more_flags* width? precision? type
fn variant_c(src: &[u8], i: usize, base_pos: usize, flags: &str) -> Option<(Seq, usize)> {
    let mut c = Cursor::new(src, base_pos);
    let name = c.name_or_empty();
    if name.is_empty() {
        return None;
    }
    let (more_flags, width, precision) = (
        c.flags(),
        c.number_or_empty(),
        c.precision_or_empty(),
    );
    let t = c.type_char()?;
    Some((
        built(src, i, c.pos(), format!("{flags}{more_flags}"), width, precision, Some(name), t),
        c.pos(),
    ))
}

/// D: width? precision? template_name (typed as `s`).
fn variant_d(src: &[u8], i: usize, base_pos: usize, flags: &str) -> Option<(Seq, usize)> {
    let mut c = Cursor::new(src, base_pos);
    let width = c.number().unwrap_or_default();
    let precision = c.precision().unwrap_or_default();
    let name = c.template_name()?;
    Some((
        built(src, i, c.pos(), flags.to_string(), width, precision, Some(name), b's'),
        c.pos(),
    ))
}

fn built(
    src: &[u8],
    i: usize,
    end: usize,
    flags: String,
    width: String,
    precision: String,
    name: Option<String>,
    type_char: u8,
) -> Seq {
    Seq {
        begin: i,
        end,
        flags,
        width,
        precision,
        name,
        type_char,
        source: String::from_utf8_lossy(&src[i..end]).into_owned(),
    }
}

pub(super) fn parse_sequences(src: &[u8]) -> Vec<Seq> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if src[i] == b'%' {
            if let Some((seq, next)) = try_seq(src, i) {
                out.push(seq);
                i = next;
                continue;
            }
        }
        i += 1;
    }
    out
}
