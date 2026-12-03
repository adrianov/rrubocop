pub(super) fn slash_parts(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    if !bytes.starts_with(b"/") || bytes.len() < 2 {
        return None;
    }
    let mut end = bytes.len() - 1;
    while end > 1 && bytes[end] != b'/' {
        end -= 1;
    }
    (end > 0).then(|| (&bytes[1..end], &bytes[end + 1..]))
}

pub(super) fn deterministic(body: &[u8]) -> bool {
    if body == b" " {
        return false;
    }
    let mut i = 0;
    while i < body.len() {
        match body[i] {
            b'\\' => {
                if i + 1 >= body.len() {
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

pub(super) fn preferred_string(body: &[u8]) -> String {
    let s = String::from_utf8_lossy(body);
    if s.contains('\'') {
        format!("\"{s}\"")
    } else {
        format!("'{s}'")
    }
}
