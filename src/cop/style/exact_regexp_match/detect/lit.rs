pub(super) fn slash_body(bytes: &[u8]) -> Option<&[u8]> {
    if !bytes.starts_with(b"/") || bytes.len() < 2 {
        return None;
    }
    let mut end = bytes.len() - 1;
    while end > 1 && bytes[end] != b'/' {
        end -= 1;
    }
    (end > 1).then(|| &bytes[1..end])
}

pub(super) fn slash_flags(bytes: &[u8]) -> &[u8] {
    slash_body(bytes).map_or(b"", |body| &bytes[body.len() + 2..])
}

fn unescape_regex_literal(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            out.push(match bytes[i + 1] {
                b'n' => '\n',
                b't' => '\t',
                b'r' => '\r',
                b'\\' => '\\',
                b'\'' => '\'',
                next => next as char,
            });
            i += 2;
        } else {
            out.push(bytes[i] as char);
            i += 1;
        }
    }
    out
}

fn deterministic_mid(mid: &[u8]) -> bool {
    let mut i = 0;
    while i < mid.len() {
        match mid[i] {
            b'\\' => {
                if i + 1 >= mid.len() {
                    return false;
                }
                i += 2;
            }
            b'.' | b'*' | b'+' | b'?' | b'[' | b']' | b'(' | b')' | b'{' | b'}' | b'|' | b'^'
            | b'$' | b'#' => return false,
            _ => i += 1,
        }
    }
    true
}

pub(super) fn exact_literal(body: &[u8]) -> Option<String> {
    if !body.starts_with(b"\\A") || !body.ends_with(b"\\z") || body.len() < 4 {
        return None;
    }
    let mid = &body[2..body.len() - 2];
    deterministic_mid(mid).then(|| unescape_regex_literal(mid))
}

pub(super) fn ruby_single_quoted(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}
