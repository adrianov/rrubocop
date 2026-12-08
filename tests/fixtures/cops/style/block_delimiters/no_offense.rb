items.each { |item| item / 5 }

things.map do |thing|
  thing
end

foo = lambda do |x|
  x
end

expect { run }.to change {
  Foo.count
}.from(0)

# Multi-line braces required inside unparenthesized kwargs (do/end would rebind).
t.input :position, collection: text_positions.map { |position|
  [label(position), position]
}

config.footer = ->(footer) {
  footer
}
