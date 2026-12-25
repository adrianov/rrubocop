//! Character-class scanner for Style/RedundantRegexpCharacterClass.
//! All offsets are content-relative (relative to the regex body start).

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ElemKind {
    Literal,
    Escape,
    Set,
    Posix,
}

pub(crate) struct Elem {
    pub start: usize,
    pub end: usize,
    pub kind: ElemKind,
}

pub(crate) struct ClassScan {
    pub start: usize,
    pub end: usize,
    pub negated: bool,
    pub elements: Vec<Elem>,
}

/// Scan one class starting at `open` (content-relative offset of `[`).
/// Returns the class and the offset just after its closing `]`.
pub(crate) fn scan_class(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    open: usize,
) -> Option<(ClassScan, usize)> {
    let cb = &bytes[content];
    let len = cb.len();
    let mut i = open + 1;
    let negated = cb.get(i) == Some(&b'^');
    if negated {
        i += 1;
    }
    let mut elements = Vec::new();
    loop {
        if i >= len {
            return None;
        }
        match scan_step(cb, len, i, negated)? {
            Step::Elem(elem) => {
                i = elem.end;
                elements.push(elem);
            }
            Step::Terminated(end) => {
                return Some((
                    ClassScan {
                        start: open,
                        end,
                        negated,
                        elements,
                    },
                    end,
                ));
            }
        }
    }
}

/// One scan unit: a member element, or the class terminator position.
enum Step {
    Elem(Elem),
    Terminated(usize),
}

fn scan_step(cb: &[u8], len: usize, i: usize, negated: bool) -> Option<Step> {
    match *cb.get(i)? {
        b'\\' => escape_element(cb, len, i).map(Step::Elem),
        b'[' => open_bracket_step(cb, i).map(Step::Elem),
        b']' => Some(close_step(i, negated)),
        _ => Some(Step::Elem(literal_elem(i, 1))),
    }
}

/// `[` opens a nested set or a POSIX bracket expression.
fn open_bracket_step(cb: &[u8], i: usize) -> Option<Elem> {
    if cb.get(i + 1) == Some(&b':') {
        posix_element(cb, i)
    } else {
        nested_set(cb, i)
    }
}

fn escape_element(cb: &[u8], len: usize, i: usize) -> Option<Elem> {
    let mut j = i + 1;
    if j >= len {
        return None;
    }
    let ch = *cb.get(j)?;
    if matches!(ch, b'u' | b'x') && cb.get(j + 1) == Some(&b'{') {
        j = brace_escape_end(cb, j + 1);
    } else {
        j += 1;
    }
    Some(Elem {
        start: i,
        end: j,
        kind: ElemKind::Escape,
    })
}

/// End offset (exclusive) of a `\u{…}`/`\x{…}` brace escape, `open_brace`
/// pointing at the `{`.
fn brace_escape_end(cb: &[u8], open_brace: usize) -> usize {
    let mut j = open_brace + 1;
    let mut braces = 1;
    while j < cb.len() && braces > 0 {
        match cb.get(j) {
            Some(b'{') => braces += 1,
            Some(b'}') => braces -= 1,
            _ => {}
        }
        j += 1;
    }
    j
}

fn posix_element(cb: &[u8], i: usize) -> Option<Elem> {
    let close = find_sub(cb, i + 2, b":]")?;
    Some(Elem {
        start: i,
        end: close,
        kind: ElemKind::Posix,
    })
}

fn nested_set(cb: &[u8], i: usize) -> Option<Elem> {
    let (inner, _) = scan_class(cb, 0..cb.len(), i)?;
    Some(Elem {
        start: i,
        end: inner.end,
        kind: ElemKind::Set,
    })
}

/// A `]` as the very first member is a literal, not the class terminator.
fn close_step(i: usize, negated: bool) -> Step {
    let first_member = if negated { 2 } else { 1 };
    if i == first_member {
        Step::Elem(literal_elem(i, 1))
    } else {
        Step::Terminated(i + 1)
    }
}

fn literal_elem(start: usize, len: usize) -> Elem {
    Elem {
        start,
        end: start + len,
        kind: ElemKind::Literal,
    }
}

pub(crate) fn find_sub(bytes: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= bytes.len() {
        return None;
    }
    bytes[from..]
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from + needle.len())
}
