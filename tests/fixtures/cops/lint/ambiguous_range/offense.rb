x || 1..2
^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.
x - 1..2
^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.
1..2.to_a
   ^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.
"a".upcase..z
^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.
q = :sym.to_s..t
    ^ Lint/AmbiguousRange: Wrap complex range boundaries with parentheses to avoid ambiguity.
