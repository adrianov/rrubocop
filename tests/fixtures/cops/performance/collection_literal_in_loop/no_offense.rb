[1, 2, 3].include?(e)

{ foo: :bar }.key?(:foo)

[1, 2, variable].include?(e)

{ foo: { bar: variable } }.key?(:foo)

[[1, 2, 3] | [2, 3, 4]].each { |e| puts e }

({ foo: :bar }.merge(baz: :quux)).each { |k, v| puts k + v }

loop do
  [1, nil, 3].compact!
end

loop do
  { foo: :bar, baz: nil }.select! { |_k, v| !v.nil? }
end

loop do
  array = [1, nil, 3]
end

loop do
  hash = { foo: :bar, baz: nil }
end

while x < 100
  puts x
end

loop do
  array.all? { |x| x > 100 }
end

[1, 2, 3].each do |x|
  puts x
end

{ foo: :bar }.each do |k, v|
  puts k
end

10.times do
  [1, 2, 3].index(e)
end

foo.loop do
  [1, 2, 3].index(e)
end

items.each do
  [1, 2, 3]&.index(e)
end

array&.each do
  [1, 2, 3].index(e)
end

previous_order_statuses = {
  cancelled: 'отменён',
  expired: 'истёк'
}.freeze

{
  voucher: { factory: :voucher, title: 'ваучер' }
}.each do |kind, config|
  previous_order_statuses.each do |status, status_name|
    puts status
  end
end
