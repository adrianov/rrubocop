x = /#{%w[a b c]}/
     ^ Lint/ArrayLiteralInRegexp: Use a character class instead of interpolating an array in a regexp.
y = /#{%w[foo bar baz]}/
     ^ Lint/ArrayLiteralInRegexp: Use alternation instead of interpolating an array in a regexp.
z = /#{[foo, bar]}/
     ^ Lint/ArrayLiteralInRegexp: Use alternation or a character class instead of interpolating an array in a regexp.
r = /a#{%i[x y]}b/
      ^ Lint/ArrayLiteralInRegexp: Use a character class instead of interpolating an array in a regexp.
r2 = %r{#{%w[a b c]}}
        ^ Lint/ArrayLiteralInRegexp: Use a character class instead of interpolating an array in a regexp.
r3 = /#{"a"}#{%w[q]}/
            ^ Lint/ArrayLiteralInRegexp: Use a character class instead of interpolating an array in a regexp.
r4 = /#{%W[a#{q} b]}/
      ^ Lint/ArrayLiteralInRegexp: Use alternation or a character class instead of interpolating an array in a regexp.
r5 = /#{[1, 2.5, :s, "t"]}/
      ^ Lint/ArrayLiteralInRegexp: Use alternation instead of interpolating an array in a regexp.
r6 = /#{[true, false, nil]}/
      ^ Lint/ArrayLiteralInRegexp: Use alternation instead of interpolating an array in a regexp.
