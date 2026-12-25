//! `%`-sequence model and scanner for Style/FormatStringToken
//! (port of `RuboCop::Cop::Utils::FormatString`).

const TYPES: &[u8] = b"bBdiouxXeEfgGaAcps";

/// One parsed `%...` sequence.
pub(super) struct Seq {
    pub begin: usize,
    pub end: usize,
    pub flags: String,
    pub width: String,
    pub precision: String,
    pub name: Option<String>,
    pub type_char: u8,
    pub source: String,
}

impl Seq {
    pub fn percent(&self) -> bool {
        self.type_char == b'%'
    }

    fn has_name(&self) -> bool {
        self.name.is_some()
    }

    /// Reference `FormatSequence#style`.
    pub fn style(&self) -> &'static str {
        if self.has_name() && self.source.contains('<') {
            "annotated"
        } else if self.has_name() && self.source.contains('{') {
            "template"
        } else {
            "unannotated"
        }
    }

    pub fn type_char_str(&self) -> String {
        (self.type_char as char).to_string()
    }
}

pub(super) struct Cursor<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(src: &'a [u8], pos: usize) -> Self {
        Self { src, pos }
    }

    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn starts_with(&self, s: &[u8]) -> bool {
        self.src[self.pos..].starts_with(s)
    }

    fn text(&self, from: usize) -> String {
        String::from_utf8_lossy(&self.src[from..self.pos]).into_owned()
    }

    /// FLAG: `[ #0+-]` or `\d+\$`.
    pub(super) fn flags(&mut self) -> String {
        let start = self.pos;
        loop {
            match self.peek() {
                Some(b' ') | Some(b'#') | Some(b'0') | Some(b'+') | Some(b'-') => {
                    self.pos += 1;
                }
                Some(c) if c.is_ascii_digit() => {
                    if !self.digit_dollar() {
                        break;
                    }
                }
                _ => break,
            }
        }
        self.text(start)
    }

    /// `\d+\$` — restored when there is no trailing `$` (false = not taken).
    fn digit_dollar(&mut self) -> bool {
        let save = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.peek() != Some(b'$') {
            self.pos = save;
            return false;
        }
        self.pos += 1;
        true
    }

    /// NUMBER: `\d+` | `*` DIGIT_DOLLAR? | `#{...}`.
    pub fn number(&mut self) -> Option<String> {
        let start = self.pos;
        match self.peek()? {
            b'*' => {
                self.star_number();
                Some(self.text(start))
            }
            b'#' if self.starts_with(b"#{") => self.brace_number(start),
            c if c.is_ascii_digit() => {
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
                Some(self.text(start))
            }
            _ => None,
        }
    }

    /// `*` followed by an optional DIGIT_DOLLAR.
    fn star_number(&mut self) {
        self.pos += 1;
        let save = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.peek() == Some(b'$') {
            self.pos += 1;
        } else {
            self.pos = save;
        }
    }

    /// `#{...}` up to the closing brace; unmatched restores `start`.
    fn brace_number(&mut self, start: usize) -> Option<String> {
        self.pos += 2;
        while self.peek().is_some() && self.peek() != Some(b'}') {
            self.pos += 1;
        }
        if self.peek() == Some(b'}') {
            self.pos += 1;
            Some(self.text(start))
        } else {
            self.pos = start;
            None
        }
    }

    /// PRECISION: `\.` NUMBER?.
    pub(super) fn precision(&mut self) -> Option<String> {
        let start = self.pos;
        if self.peek() != Some(b'.') {
            return None;
        }
        self.pos += 1;
        let _num = self.number().unwrap_or_default();
        Some(self.text(start))
    }

    /// NAME: `<\w+>`.
    pub(super) fn name(&mut self) -> Option<String> {
        let start = self.pos;
        if self.peek() != Some(b'<') {
            return None;
        }
        self.pos += 1;
        let name = self.word()?;
        if self.peek() != Some(b'>') {
            self.pos = start;
            return None;
        }
        self.pos += 1;
        Some(name)
    }

    /// TEMPLATE_NAME: `(?<!#)\{\w+\}`.
    pub(super) fn template_name(&mut self) -> Option<String> {
        let start = self.pos;
        if self.peek() != Some(b'{') || self.preceded_by_hash(start) {
            return None;
        }
        self.pos += 1;
        let name = self.word()?;
        if self.peek() != Some(b'}') {
            self.pos = start;
            return None;
        }
        self.pos += 1;
        Some(name)
    }

    /// `(?<!#)` — the byte before `start` is `#`.
    fn preceded_by_hash(&self, start: usize) -> bool {
        start > 0 && self.src[start - 1] == b'#'
    }

    /// `\w+` run at the cursor; None when empty.
    fn word(&mut self) -> Option<String> {
        let name_start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_') {
            self.pos += 1;
        }
        let name = self.text(name_start);
        (!name.is_empty()).then_some(name)
    }

    pub(super) fn type_char(&mut self) -> Option<u8> {
        let c = self.peek()?;
        if TYPES.contains(&c) {
            self.pos += 1;
            Some(c)
        } else {
            None
        }
    }

    /// `unwrap_or_default` shorthands (variant sweeps treat misses as empty).
    pub(super) fn number_or_empty(&mut self) -> String {
        self.number().unwrap_or_default()
    }

    pub(super) fn precision_or_empty(&mut self) -> String {
        self.precision().unwrap_or_default()
    }

    pub(super) fn name_or_empty(&mut self) -> String {
        self.name().unwrap_or_default()
    }

    pub fn pos(&self) -> usize {
        self.pos
    }
}
