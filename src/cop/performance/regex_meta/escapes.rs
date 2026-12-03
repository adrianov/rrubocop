//! Ruby string-literal escape handling for regexp bodies.

/// Interpret backslash escapes the way a double-quoted Ruby literal would.
pub fn interpret_string_escapes(body: &str) -> String {
    let mut out = String::new();
    let mut chars = body.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let Some(next) = chars.next() else {
            out.push('\\');
            break;
        };
        match next {
            '\n' => {}
            'x' => push_code(&mut out, take_hex(&mut chars, 2)),
            'u' => push_unicode(&mut out, &mut chars),
            other => out.push(control_escape(other).unwrap_or(other)),
        }
    }
    out
}

fn control_escape(ch: char) -> Option<char> {
    match ch {
        'a' => Some('\x07'),
        'b' => Some('\x08'),
        'e' => Some('\x1b'),
        'f' => Some('\x0c'),
        'n' => Some('\n'),
        'r' => Some('\r'),
        's' => Some(' '),
        't' => Some('\t'),
        'v' => Some('\x0b'),
        _ => None,
    }
}

fn take_hex(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, max: usize) -> Option<u32> {
    let mut digits = String::new();
    while digits.len() < max && chars.peek().is_some_and(char::is_ascii_hexdigit) {
        digits.extend(chars.next());
    }
    u32::from_str_radix(&digits, 16).ok()
}

fn push_code(out: &mut String, code: Option<u32>) {
    out.extend(code.and_then(char::from_u32));
}

fn push_unicode(out: &mut String, chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    if chars.next_if_eq(&'{').is_none() {
        return push_code(out, take_hex(chars, 4));
    }
    let braced: String = chars.by_ref().take_while(|&c| c != '}').collect();
    for hex in braced.split_whitespace() {
        push_code(out, u32::from_str_radix(hex, 16).ok());
    }
}
