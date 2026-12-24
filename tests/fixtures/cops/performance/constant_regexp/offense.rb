pattern.scan(TOKEN).reject { |token| token.match?(/\A#{SEPARATORS}\Z/) }
                                                  ^^^^^^^^^^^^^^^^^^^^ Performance/ConstantRegexp: Extract this regexp into a constant, memoize it, or append an `/o` option to its options.

token.match?(%r{\A#{SEPARATORS}\Z})
             ^^^^^^^^^^^^^^^^^^^^^ Performance/ConstantRegexp: Extract this regexp into a constant, memoize it, or append an `/o` option to its options.

token.match?(%r{foo#{SEPARATORS}})
             ^^^^^^^^^^^^^^^^^^^^ Performance/ConstantRegexp: Extract this regexp into a constant, memoize it, or append an `/o` option to its options.
