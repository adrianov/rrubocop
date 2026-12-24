items.all? { |item| pattern === item }
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantEqualityComparisonBlock: Use `all?(pattern)` instead of block.

items.all? { |item| item == other }
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantEqualityComparisonBlock: Use `all?(other)` instead of block.

items.all? { |item| item.is_a?(Klass) }
      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantEqualityComparisonBlock: Use `all?(Klass)` instead of block.
