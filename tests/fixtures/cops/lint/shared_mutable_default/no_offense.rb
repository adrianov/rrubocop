# frozen_string_literal: true

Hash.new(0)
Hash.new({ capacity: 5 })
Hash.new(capacity: 5)
Hash.new([], capacity: 5)
Hash.new { |h, k| h[k] = [] }
Foo.new([])
