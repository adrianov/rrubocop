foo == 0
^^^^^^^^ Style/NumericPredicate: Use `foo.zero?` instead of `foo == 0`.
0 > foo
^^^^^^^ Style/NumericPredicate: Use `foo.negative?` instead of `0 > foo`.
bar.baz > 0
^^^^^^^^^^^ Style/NumericPredicate: Use `bar.baz.positive?` instead of `bar.baz > 0`.
0 == foo
^^^^^^^^ Style/NumericPredicate: Use `foo.zero?` instead of `0 == foo`.
0 < foo
^^^^^^^ Style/NumericPredicate: Use `foo.positive?` instead of `0 < foo`.
a + b == 0
^^^^^^^^^^ Style/NumericPredicate: Use `(a + b).zero?` instead of `a + b == 0`.
(x + y) == 0
^^^^^^^^^^^^ Style/NumericPredicate: Use `(x + y).zero?` instead of `(x + y) == 0`.
foo.bar == 0
^^^^^^^^^^^^ Style/NumericPredicate: Use `foo.bar.zero?` instead of `foo.bar == 0`.
foo == 0 && bar == 0
^^^^^^^^ Style/NumericPredicate: Use `foo.zero?` instead of `foo == 0`.
            ^^^^^^^^ Style/NumericPredicate: Use `bar.zero?` instead of `bar == 0`.
foo == -0
^^^^^^^^^ Style/NumericPredicate: Use `foo.zero?` instead of `foo == -0`.
