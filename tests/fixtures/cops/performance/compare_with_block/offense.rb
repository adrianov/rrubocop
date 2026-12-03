array.sort { |a, b| a.foo <=> b.foo }
      ^^^^ Performance/CompareWithBlock: Use `sort_by(&:foo)` instead of `sort { |a, b| a.foo <=> b.foo }`.

array.sort! { |a, b| a.foo <=> b.foo }
      ^^^^^ Performance/CompareWithBlock: Use `sort_by!(&:foo)` instead of `sort! { |a, b| a.foo <=> b.foo }`.

array.max { |a, b| a.foo <=> b.foo }
      ^^^ Performance/CompareWithBlock: Use `max_by(&:foo)` instead of `max { |a, b| a.foo <=> b.foo }`.

array.min { |a, b| a.foo <=> b.foo }
      ^^^ Performance/CompareWithBlock: Use `min_by(&:foo)` instead of `min { |a, b| a.foo <=> b.foo }`.

array.minmax { |a, b| a.foo <=> b.foo }
      ^^^^^^ Performance/CompareWithBlock: Use `minmax_by(&:foo)` instead of `minmax { |a, b| a.foo <=> b.foo }`.

array.sort { |a, b| a[:foo] <=> b[:foo] }
      ^^^^ Performance/CompareWithBlock: Use `sort_by { |a| a[:foo] }` instead of `sort { |a, b| a[:foo] <=> b[:foo] }`.

array.sort { |a, b| a['foo'] <=> b['foo'] }
      ^^^^ Performance/CompareWithBlock: Use `sort_by { |a| a['foo'] }` instead of `sort { |a, b| a['foo'] <=> b['foo'] }`.

array.sort { |a, b| a[1] <=> b[1] }
      ^^^^ Performance/CompareWithBlock: Use `sort_by { |a| a[1] }` instead of `sort { |a, b| a[1] <=> b[1] }`.

array.sort do |x, y|
      ^^^^^^^^^^^^^^ Performance/CompareWithBlock: Use `sort_by(&:foo)` instead of `sort { |x, y| x.foo <=> y.foo }`.
  x.foo <=> y.foo
end
