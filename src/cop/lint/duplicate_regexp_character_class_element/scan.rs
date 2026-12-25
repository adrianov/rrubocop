//! Character-class scanner for Lint/DuplicateRegexpCharacterClassElement.
//!
//! Elements mirror the regexp_parser expression set the reference dedups:
//! literal chars, escapes, `[:posix:]` classes, nested `[...]`, and `x-y`
//! ranges (a dash merges an eligible member with the following unit). Texts
//! are compared per character class; repeats are reported.

use std::collections::HashMap;

use super::escape::escape_len;

/// Byte-view of a class body: (absolute offset, byte) pairs.
pub(super) type Body = [(usize, u8)];

/// Scan one class body starting after its `[`. Returns the index just past
/// the closing `]` (or `end` when unterminated); duplicates go onto `dups`.
pub(super) fn scan_class(
    bytes: &Body,
    mut i: usize,
    end: usize,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut last: Option<(usize, usize, bool)> = None; // (index, len, range-eligible)
    if i < end && bytes[i].1 == b'^' {
        i += 1; // negation marker, not a member
    }
    if i < end && bytes[i].1 == b']' {
        track(bytes, i, 1, &mut seen, &mut last, true, dups); // `[]]`: literal `]`
        i += 1;
    }
    scan_elements(bytes, i, end, &mut seen, &mut last, dups)
}

/// The member loop: classify the unit at `i`, then advance past it.
fn scan_elements(
    bytes: &Body,
    mut i: usize,
    end: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    while i < end {
        i = match bytes[i].1 {
            b']' => return i + 1,
            b'[' if posix_at(bytes, i) => {
                member(bytes, i, posix_len(bytes, i, end), seen, last, dups)
            }
            b'[' => nested_member(bytes, i, end, seen, last, dups),
            b'-' => dash_element(bytes, i, end, seen, last, dups),
            b'&' if bytes.get(i + 1).map(|p| p.1) == Some(b'&') => {
                *last = None; // `&&` separates sequences
                i + 2
            }
            // escapes and plain chars are both eligible single members
            _ => member(bytes, i, unit_len(bytes, i, end), seen, last, dups),
        };
    }
    end
}

/// Byte length of the unit at `i`: escape sequence or literal character.
fn unit_len(bytes: &Body, i: usize, end: usize) -> usize {
    match bytes[i].1 {
        b'\\' => escape_len(bytes, i, end),
        _ => char_len(bytes, i, end),
    }
}

/// Register an eligible member at `i` (escape, posix class, plain char).
fn member(
    bytes: &Body,
    i: usize,
    len: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    track(bytes, i, len, seen, last, true, dups);
    i + len
}

/// Register a nested `[...]` set (one member of its parent, not rangeable).
fn nested_member(
    bytes: &Body,
    i: usize,
    end: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    let after = scan_class(bytes, i + 1, end, dups);
    track(bytes, i, after - i, seen, last, false, dups);
    after
}

/// Register the member at `i` (len bytes); a repeat of its text is a dup.
fn track(
    bytes: &Body,
    i: usize,
    len: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    eligible: bool,
    dups: &mut Vec<(usize, usize)>,
) {
    let len = contiguous_len(bytes, i, len);
    let key = key_of(bytes, i, len);
    if seen.insert(key, i).is_some() {
        dups.push((bytes[i].0, len));
    }
    *last = Some((i, len, eligible));
}

/// `-` as range joiner or literal dash. A range merges the previous eligible
/// member with the following unit; the lone start char is then subsumed.
fn dash_element(
    bytes: &Body,
    i: usize,
    end: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    let rangeable = last
        .filter(|e| e.2 && i + 1 < end && bytes[i + 1].1 != b']' && bytes[i + 1].1 != b'[');
    let Some((pi, plen, _)) = rangeable else {
        track(bytes, i, 1, seen, last, true, dups);
        return i + 1;
    };
    let Some(next) = unit_after_dash(bytes, i + 1, end) else {
        track(bytes, i, 1, seen, last, true, dups);
        return i + 1;
    };
    form_range(bytes, i, pi, plen, next, seen, last, dups)
}

/// Merge `prev - next` into one range member and register it.
fn form_range(
    bytes: &Body,
    i: usize,
    pi: usize,
    plen: usize,
    next: usize,
    seen: &mut HashMap<String, usize>,
    last: &mut Option<(usize, usize, bool)>,
    dups: &mut Vec<(usize, usize)>,
) -> usize {
    let start_key = key_of(bytes, pi, plen);
    if seen.get(&start_key) == Some(&pi) {
        seen.remove(&start_key);
    }
    let len = i + 1 + next - pi;
    if seen.insert(key_of(bytes, pi, len), pi).is_some() {
        dups.push((bytes[pi].0, len));
    }
    *last = Some((pi, len, false));
    i + 1 + next
}

/// Byte advance of the unit a dash may range into (`None`: stays literal).
fn unit_after_dash(bytes: &Body, i: usize, end: usize) -> Option<usize> {
    let raw = match bytes.get(i)?.1 {
        b'\\' => escape_len(bytes, i, end),
        b'[' if posix_at(bytes, i) => posix_len(bytes, i, end),
        _ => char_len(bytes, i, end),
    };
    Some(contiguous_len(bytes, i, raw))
}

/// Byte count of the member at `i`, clamped where a span would cross an
/// interpolation gap (offsets stop advancing by 1).
fn contiguous_len(bytes: &Body, i: usize, len: usize) -> usize {
    let mut len = len.min(bytes.len() - i);
    while len > 1 && bytes[i + len - 1].0 != bytes[i + len - 2].0 + 1 {
        len -= 1;
    }
    len
}

/// Member text as a lookup key (decoded span).
fn key_of(bytes: &Body, i: usize, len: usize) -> String {
    let raw: Vec<u8> = bytes[i..i + len].iter().map(|p| p.1).collect();
    String::from_utf8_lossy(&raw).into_owned()
}

pub(super) fn is_octal(b: u8) -> bool {
    (b'0'..=b'7').contains(&b)
}

/// `[:name:]` opener at `i`.
fn posix_at(bytes: &Body, i: usize) -> bool {
    bytes.get(i + 1).map(|p| p.1) == Some(b':')
}

/// Posix class `[:alpha:]` (negated `[:^alpha:]` included): one element.
fn posix_len(bytes: &Body, i: usize, end: usize) -> usize {
    let mut j = i + 2;
    while j + 1 < end && !(bytes[j].1 == b':' && bytes[j + 1].1 == b']') {
        j += 1;
    }
    (j + 2 - i).min(end - i)
}

/// UTF-8 length of the character starting at `i`.
fn char_len(bytes: &Body, i: usize, end: usize) -> usize {
    let raw = match bytes[i].1 {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    };
    raw.min(end - i)
}
