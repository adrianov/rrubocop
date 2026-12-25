/(?<foo>FOO)(BAR)/
^^^^^^^^^^^^^^^^^^ Lint/MixedRegexpCaptureTypes: Do not mix named captures and numbered captures in a Regexp literal.
/(?<f>F)((?:(B))C)/
^^^^^^^^^^^^^^^^^^ Lint/MixedRegexpCaptureTypes: Do not mix named captures and numbered captures in a Regexp literal.
%r{(?<x>y)(z)}
^^^^^^^^^^^^^^ Lint/MixedRegexpCaptureTypes: Do not mix named captures and numbered captures in a Regexp literal.
/(?'n'q)(w)/
^^^^^^^^^^^^ Lint/MixedRegexpCaptureTypes: Do not mix named captures and numbered captures in a Regexp literal.
