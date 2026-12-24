items.all?(pattern)
items.all?(Klass)
items.all? { |item| item =~ pattern }
items.all? { |item| item.match?(pattern) }
