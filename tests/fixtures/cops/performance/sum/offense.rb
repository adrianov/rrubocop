[1, 2, 3].inject(:+)
          ^^^^^^^^^^ Performance/Sum: Use `sum` instead of `inject(:+)`.

[1, 2, 3].reduce(10, :+)
          ^^^^^^^^^^^^^^ Performance/Sum: Use `sum(10)` instead of `reduce(10, :+)`.

[1, 2, 3].reduce { |acc, elem| acc + elem }
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Sum: Use `sum` instead of `reduce { |acc, elem| acc + elem }`.

[1, 2, 3].map { |elem| elem ** 2 }.sum
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/Sum: Use `sum { |elem| elem ** 2 }` instead of `map { ... }.sum`.

[1, 2, 3].map(&:count).sum
          ^^^^^^^^^^^^^^^^ Performance/Sum: Use `sum(&:count)` instead of `map { ... }.sum`.
