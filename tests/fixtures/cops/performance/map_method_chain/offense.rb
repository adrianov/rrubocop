array.map(&:foo).map(&:bar)
      ^^^^^^^^^^^^^^^^^^^^^ Performance/MapMethodChain: Use `map { |x| x.foo.bar }` instead of `map` method chain.
