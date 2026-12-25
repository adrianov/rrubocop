x.dig(:a).dig(:b)
  ^^^^^^^^^^^^^^^ Style/DigChain: Use `dig(:a, :b)` instead of chaining.
x.dig(:a, :b)&.dig(:c)
  ^^^^^^^^^^^^^^^^^^^^ Style/DigChain: Use `dig(:a, :b, :c)` instead of chaining.
y.dig(:a).dig(:b).dig(:c)
  ^^^^^^^^^^^^^^^^^^^^^^^ Style/DigChain: Use `dig(:a, :b, :c)` instead of chaining.
