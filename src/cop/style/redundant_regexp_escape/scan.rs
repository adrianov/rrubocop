//! Bounded scan of regexp content for Style/RedundantRegexpEscape:
//! collects escapes while skipping interpolations and tracking class depth.

/// Record the escape at `i`; returns the next scan index (None = stop).
fn escape_at(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    depth: usize,
    out: &mut Vec<Escape>,
) -> Option<usize> {
    let after = i + 1;
    if after >= content.end {
        return None;
    }
    let ch = bytes[after];
    if matches!(ch, b'u' | b'x') && bytes.get(after + 1) == Some(&b'{') {
        // Multi-byte brace escapes: \u{...} / \x{...}
        out.push(Escape {
            offset: i - content.start,
            ch,
            within_class: depth > 0,
        });
        return Some(skip_braces(bytes, after + 2, content.end));
    }
    out.push(Escape {
        offset: i - content.start,
        ch,
        within_class: depth > 0,
    });
    Some(i + 2)
}

/// Skip to just past the matching closing brace.
fn skip_braces(bytes: &[u8], from: usize, end: usize) -> usize {
    let mut j = from;
    let mut braces = 1;
    while j < end && braces > 0 {
        if bytes[j] == b'{' {
            braces += 1;
        } else if bytes[j] == b'}' {
            braces -= 1;
        }
        j += 1;
    }
    j
}

pub(crate) struct Escape {
    /// Content offset of the backslash.
    pub offset: usize,
    pub ch: u8,
    pub within_class: bool,
}

/// Bounded scan of regexp content: collects escapes, skipping interpolations
/// and tracking character-class depth.
pub(crate) fn escapes(bytes: &[u8], content: std::ops::Range<usize>) -> Vec<Escape> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut i = content.start;
    while i < content.end {
        let next = content_step(bytes, content.clone(), i, &mut depth, &mut out);
        let Some(next) = next else {
            break;
        };
        i = next;
    }
    out
}

/// Advance past one content unit, tracking class depth; None = stop.
fn content_step(
    bytes: &[u8],
    content: std::ops::Range<usize>,
    i: usize,
    depth: &mut usize,
    out: &mut Vec<Escape>,
) -> Option<usize> {
    match bytes[i] {
        b'\\' => escape_at(bytes, content, i, *depth, out),
        b'#' if interp_opens(bytes, i) => {
            // Interpolation: skip to the matching closing brace.
            Some(skip_braces(bytes, i + 2, content.end))
        }
        b'[' | b']' => bracket_step(bytes, i, depth),
        _ => Some(i + 1),
    }
}

fn interp_opens(bytes: &[u8], i: usize) -> bool {
    bytes.get(i + 1) == Some(&b'{')
}

/// `[` opens a class, `]` closes one; both are single-byte steps.
fn bracket_step(bytes: &[u8], i: usize, depth: &mut usize) -> Option<usize> {
    if bytes[i] == b'[' {
        *depth += 1;
    } else {
        *depth = depth.saturating_sub(1);
    }
    Some(i + 1)
}

