[1, 2, 3].map { |e| [e, e] }.flatten(1)
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/FlatMap: Use `flat_map` instead of `map...flatten`.

[1, 2, 3].collect { |e| [e, e] }.flatten(1)
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/FlatMap: Use `flat_map` instead of `collect...flatten`.

[1, 2, 3].map(&:foo).flatten(1)
          ^^^^^^^^^^^^^^^^^^^^^ Performance/FlatMap: Use `flat_map` instead of `map...flatten`.

[1, 2, 3].map { |e| [e, e] }.flatten!(1)
          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/FlatMap: Use `flat_map` instead of `map...flatten!`.

[1, 2, 3].map do |e|
          ^^^^^^^^^^ Performance/FlatMap: Use `flat_map` instead of `map...flatten`.
  [e, e]
end.flatten(1)
