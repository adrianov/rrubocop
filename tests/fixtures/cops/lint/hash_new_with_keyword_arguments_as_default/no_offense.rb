Hash.new
Hash.new(0)
Hash.new({ key: :value })
Hash.new { |h, k| h[k] = [] }
Hash.new(capacity: 42)
Other.new(key: :value)
