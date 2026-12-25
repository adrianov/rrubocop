# frozen_string_literal: true

r1 = /abc]123/
         ^ Lint/UnescapedBracketInRegexp: Regular expression has `]` without escape.
r3 = /[a]b]/
          ^ Lint/UnescapedBracketInRegexp: Regular expression has `]` without escape.
r4 = Regexp.new('abc]123')
                    ^ Lint/UnescapedBracketInRegexp: Regular expression has `]` without escape.
r9 = /a]b]c/
       ^ Lint/UnescapedBracketInRegexp: Regular expression has `]` without escape.
         ^ Lint/UnescapedBracketInRegexp: Regular expression has `]` without escape.
