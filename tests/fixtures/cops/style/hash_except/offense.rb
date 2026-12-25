{foo: 1, bar: 2, baz: 3}.reject { |k, v| k == :bar }
                         ^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
{foo: 1, bar: 2, baz: 3}.select { |k, v| k != :bar }
                         ^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
{foo: 1, bar: 2, baz: 3}.filter { |k, v| k != :bar }
                         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
{foo: 1, bar: 2}.reject { |k, v| %i[bar].include?(k) }
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
{foo: 1, bar: 2}.select { |k, v| !%i[bar].include?(k) }
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
{foo: 1, bar: 2}.select { |k, v| !%i[bar baz].include?(k) }
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar, :baz)` instead.
{foo: 1, bar: 2}.select { |k, v| k != 'bar' }
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except('bar')` instead.
{foo: 1, bar: 2}.reject { |k, v| [:bar].include?(k) }
                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashExcept: Use `except(:bar)` instead.
