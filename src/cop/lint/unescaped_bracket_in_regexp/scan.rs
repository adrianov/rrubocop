//! Bounded literal-run scanner for Lint/UnescapedBracketInRegexp.
//!
//! The reference scans regexp_parser's LITERAL expressions with
//! `/(?<!\\)\]/` and skips a `]` at position 0 of a run (Ruby itself does
//! not warn there). Literal runs restart after every non-literal token
//! (escape, class, group, anchor, alternation, quantifier, interpolation),
//! which this scanner reproduces with a `prev_literal` flag.

struct Scanner<'a> {
    bytes: &'a [u8],
    /// Byte offset of `bytes[0]` in the file.
    base: usize,
    /// Inclusive ranges (file offsets) skipped as interpolation text.
    interps: &'a [(usize, usize)],
    pos: usize,
    in_class: bool,
    class_first: bool,
    prev_literal: bool,
    hits: Vec<usize>,
}

impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8], base: usize, interps: &'a [(usize, usize)]) -> Self {
        Self {
            bytes,
            base,
            interps,
            pos: 0,
            in_class: false,
            class_first: false,
            prev_literal: false,
            hits: Vec::new(),
        }
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        let at = self.pos + ahead;
        if self.at_interpolation(at) {
            return None;
        }
        self.bytes.get(at).copied()
    }

    fn at_interpolation(&self, at: usize) -> bool {
        self.interps.iter().any(|(s, e)| at >= *s && at < *e)
    }

    fn run(&mut self) {
        while self.pos < self.bytes.len() {
            if self.at_interpolation(self.pos) {
                // interpolation text is opaque; it breaks the literal run
                self.pos += 1;
                self.prev_literal = false;
                continue;
            }
            if self.in_class {
                self.step_in_class();
            } else {
                self.step_outside();
            }
        }
    }

    fn step_in_class(&mut self) {
        match self.bytes[self.pos] {
            b'\\' => self.step_escape(),
            b']' => self.step_class_close(),
            b'[' => self.step_inner_bracket(),
            _ => {
                self.pos += 1;
                // a literal `]` is only allowed as the very first
                // class content (`[]]`)
                self.class_first = false;
            }
        }
    }

    fn step_outside(&mut self) {
        match self.bytes[self.pos] {
            b'\\' => self.step_escape(),
            b'[' => self.step_class_open(),
            b']' => {
                if self.prev_literal {
                    self.hits.push(self.base + self.pos);
                }
                self.pos += 1;
                self.prev_literal = true;
            }
            b'(' => {
                self.prev_literal = false;
                self.consume_group_header();
            }
            b')' | b'|' | b'^' | b'$' | b'.' | b'*' | b'+' | b'?' => {
                self.pos += 1;
                self.prev_literal = false;
            }
            b'{' if matches!(self.peek(1), Some(c) if c.is_ascii_digit()) => {
                self.consume_quantifier();
            }
            _ => {
                self.pos += 1;
                self.prev_literal = true;
            }
        }
    }

    fn step_escape(&mut self) {
        self.pos += 2;
        self.prev_literal = false;
    }

    fn step_class_open(&mut self) {
        self.pos += 1;
        self.in_class = true;
        self.class_first = true;
        self.prev_literal = false;
    }

    fn step_class_close(&mut self) {
        self.pos += 1;
        if self.class_first {
            self.class_first = false; // literal first `]`
        } else {
            self.in_class = false;
            self.prev_literal = false;
        }
    }

    /// `[` inside a class: a POSIX class `[:alpha:]` is one opaque token.
    fn step_inner_bracket(&mut self) {
        if self.peek(1) == Some(b':') {
            self.consume_posix();
            return;
        }
        self.pos += 1;
    }

    fn consume_posix(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos] != b':' {
            self.pos += 1;
        }
        self.pos += 1;
    }

    fn consume_quantifier(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos] != b'}' {
            self.pos += 1;
        }
        self.pos += 1;
        self.prev_literal = false;
    }

    /// `(?<name>` / `(?'name'` headers are non-literal tokens.
    fn consume_group_header(&mut self) {
        self.pos += 1;
        if self.peek(0) != Some(b'?') {
            return;
        }
        self.pos += 1;
        let closer = match self.peek(0) {
            Some(b'<') => Some(b'>'),
            Some(b'\'') => Some(b'\''),
            _ => None,
        };
        if let Some(closer) = closer {
            self.pos += 1;
            while self.pos < self.bytes.len() && self.bytes[self.pos] != closer {
                self.pos += 1;
            }
            self.pos += 1;
        }
    }
}

/// `]` offense sites for a literal body: one scanner runs over the whole
/// body so class/run state carries across string_content pieces and
/// interpolation ranges stay opaque.
pub(super) fn scan_body(bytes: &[u8], base: usize, interps: &[(usize, usize)]) -> Vec<usize> {
    let mut scanner = Scanner::new(bytes, base, interps);
    scanner.run();
    scanner.hits
}
