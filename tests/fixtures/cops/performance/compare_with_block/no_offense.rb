array.sort
array.sort { |a, b| a.foo <=> b.bar }
array.sort { |a, b| a.foo <=> a.foo }
array.sort { |a, b| b.foo <=> a.foo }
array.sort { |a, b| a.foo(1) <=> b.foo(1) }
array.sort { |a, b| a[foo] <=> b[foo] }
array.sort { |a, b| a[:foo, 1] <=> b[:foo, 1] }
array.sort { |a, b| a[:foo] <=> b[:bar] }
array.sort { |a, b| a&.foo <=> b&.foo }
array.sort { |a, b| a.foo > b.foo }
array.sort { |a| a.foo }
array.sort { |a, b| puts a; a.foo <=> b.foo }
array.sort_by(&:foo)
array.sort_by { |a| a[:foo] }
array.max(2) { |a, b| a.foo <=> b.foo }
