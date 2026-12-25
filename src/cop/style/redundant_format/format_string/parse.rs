//! Format-sequence parsing for Style/RedundantFormat.
//! Mirrors lib/rubocop/cop/utils/format_string.rb parsing semantics.

pub(crate) struct Seq {
    pub start: usize,
    pub end: usize,
    pub flags: String,
    pub width: Option<usize>,
    pub width_star: bool,
    pub precision: Option<usize>,
    pub precision_star: bool,
    pub type_char: char,
    pub name: Option<String>,
    pub annotated: bool,
    pub template: bool,
    pub arg_number: Option<usize>,
}

/// Value of an argument node as Ruby's `format` would receive it.
#[derive(Clone)]
pub(crate) enum Value {
    Str(String),
}

impl Seq {
    fn blank(start: usize, end: usize, type_char: char) -> Self {
        Seq {
            start,
            end,
            flags: String::new(),
            width: None,
            width_star: false,
            precision: None,
            precision_star: false,
            type_char,
            name: None,
            annotated: false,
            template: false,
            arg_number: None,
        }
    }
}

pub(crate) fn parse_sequences(string: &str) -> Vec<Seq> {
    let bytes = string.as_bytes();
    let mut seqs = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'%' {
            i += 1;
            continue;
        }
        if let Some((seq, next)) = parse_one(string, i) {
            seqs.push(seq);
            i = next;
        } else {
            i += 1;
        }
    }
    seqs
}

fn parse_one(string: &str, start: usize) -> Option<(Seq, usize)> {
    let rest = &string[start + 1..];
    if let Some(done) = literal_percent(rest, start) {
        return done;
    }
    let mut p = ParsePos::new(rest);
    let fields = scan_fields(&mut p);
    let type_char = p.rest.as_bytes().get(p.pos).copied()?;
    if !type_char.is_ascii_alphabetic() {
        return None;
    }
    let end = start + 1 + p.pos + 1;
    Some((
        p.build(start, end, type_char as char, fields.0, fields.1, fields.2),
        end,
    ))
}

/// Run the cursor through flags, arg number, width, precision, and name.
fn scan_fields(p: &mut ParsePos<'_>) -> (Option<usize>, Option<usize>, Option<(char, String)>) {
    p.parse_flags();
    p.parse_arg_number();
    let width = p.parse_width();
    let precision = p.parse_precision();
    let name = p.parse_name();
    (width, precision, name)
}

/// `%%` is a literal percent, not a sequence.
fn literal_percent(rest: &str, start: usize) -> Option<Option<(Seq, usize)>> {
    (rest.as_bytes().first() == Some(&b'%'))
        .then(|| Some((Seq::blank(start, start + 2, '%'), start + 2)))
}

/// Cursor over the text following `%` in one format sequence.
struct ParsePos<'a> {
    rest: &'a str,
    pos: usize,
    flags: String,
    arg_number: Option<usize>,
    width_star: bool,
    precision_star: bool,
}

impl<'a> ParsePos<'a> {
    fn new(rest: &'a str) -> Self {
        ParsePos {
            rest,
            pos: 0,
            flags: String::new(),
            arg_number: None,
            width_star: false,
            precision_star: false,
        }
    }

    fn byte(&self, at: usize) -> Option<u8> {
        self.rest.as_bytes().get(at).copied()
    }

    fn parse_flags(&mut self) {
        while let Some(b) = self.byte(self.pos) {
            if b" #0+-".contains(&b) {
                self.flags.push(b as char);
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_arg_number(&mut self) {
        if !self.byte(self.pos).is_some_and(|b| b.is_ascii_digit()) {
            return;
        }
        let (num, next) = digits(self.rest.as_bytes(), self.pos);
        if self.byte(next) == Some(b'$') {
            self.arg_number = num.parse().ok();
            self.pos = next + 1;
        }
    }

    fn parse_width(&mut self) -> Option<usize> {
        if self.byte(self.pos) == Some(b'*') {
            self.pos += 1;
            self.width_star = true;
            self.skip_star_arg_number();
            return None;
        }
        if !self.byte(self.pos).is_some_and(|b| b.is_ascii_digit()) {
            return None;
        }
        let (num, next) = digits(self.rest.as_bytes(), self.pos);
        self.pos = next;
        num.parse().ok()
    }

    /// `*N$` after a star width names the width argument; consume and ignore.
    fn skip_star_arg_number(&mut self) {
        if !self.byte(self.pos).is_some_and(|b| b.is_ascii_digit()) {
            return;
        }
        let (_, next) = digits(self.rest.as_bytes(), self.pos);
        if self.byte(next) == Some(b'$') {
            self.pos = next + 1;
        }
    }

    fn parse_precision(&mut self) -> Option<usize> {
        if self.byte(self.pos) != Some(b'.') {
            return None;
        }
        self.pos += 1;
        if self.byte(self.pos) == Some(b'*') {
            self.pos += 1;
            self.precision_star = true;
            return None;
        }
        if !self.byte(self.pos).is_some_and(|b| b.is_ascii_digit()) {
            return None;
        }
        let (num, next) = digits(self.rest.as_bytes(), self.pos);
        self.pos = next;
        num.parse().ok()
    }

    fn parse_name(&mut self) -> Option<(char, String)> {
        let open = self.byte(self.pos)?;
        if open != b'<' && open != b'{' {
            return None;
        }
        let close_char = if open == b'<' { '>' } else { '}' };
        let close = self.rest[self.pos..].find(close_char)? + self.pos;
        let name = self.rest[self.pos + 1..close].to_string();
        self.pos = close + 1;
        Some((open as char, name))
    }

    fn build(
        self,
        start: usize,
        end: usize,
        type_char: char,
        width: Option<usize>,
        precision: Option<usize>,
        name: Option<(char, String)>,
    ) -> Seq {
        let (annotated, template, name) = match name {
            Some(('<', n)) => (true, false, Some(n)),
            Some(('{', n)) => (false, true, Some(n)),
            _ => (false, false, None),
        };
        Seq {
            start,
            end,
            flags: self.flags,
            width,
            width_star: self.width_star,
            precision,
            precision_star: self.precision_star,
            type_char,
            name,
            annotated,
            template,
            arg_number: self.arg_number,
        }
    }
}

fn digits(bytes: &[u8], from: usize) -> (String, usize) {
    let mut end = from;
    while bytes.get(end).is_some_and(|b| b.is_ascii_digit()) {
        end += 1;
    }
    (String::from_utf8_lossy(&bytes[from..end]).into_owned(), end)
}
