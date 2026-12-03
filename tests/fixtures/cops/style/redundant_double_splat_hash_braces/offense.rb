do_something(**{foo: bar, baz: qux})
             ^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantDoubleSplatHashBraces: Remove the redundant double splat and braces, use keyword arguments directly.

do_something(**{foo: bar}.merge(options))
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantDoubleSplatHashBraces: Remove the redundant double splat and braces, use keyword arguments directly.
