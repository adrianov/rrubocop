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
