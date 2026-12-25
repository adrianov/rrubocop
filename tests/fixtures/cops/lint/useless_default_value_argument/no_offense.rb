x.fetch(key) { block_value }
x.fetch(key, default_value)
x.fetch(key, default: value) { block_value }
x.fetch(key, **kwarg) { block_value }
x.fetch(key, default_value, third_argument) { block_value }
fetch(key, default_value) { |arg| arg }
Array.new(size) { block_value }
Array.new(size, default_value)
x.fetch(key, {})
