ary.map(&:foo).compact
    ^^^^^^^^^^^^^^^^^^ Performance/MapCompact: Use `filter_map` instead.

ary.collect(&:foo).compact
    ^^^^^^^^^^^^^^^^^^^^^^ Performance/MapCompact: Use `filter_map` instead.

ary.map { |x| x.foo }.compact
    ^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/MapCompact: Use `filter_map` instead.
