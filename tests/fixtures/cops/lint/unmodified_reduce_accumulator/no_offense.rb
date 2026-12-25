values.reduce(:+)
values.reduce do
  do_something
end
values.reduce(:+) { |result, value| }
values.reduce(true) do |result, value|
  next false if something?
  true
end
values.reduce(false) do |acc, el|
  acc == el
end
values.reduce(0) do |acc, el|
  acc
end
values.reduce(0) do |acc, el|
  acc = el
end
values.reduce(0) do |acc, el|
  acc += el
end
values.reduce(0) do |acc, el|
  el += acc
end
values.reduce(0) do |acc, el|
  acc || el
end
values.reduce(0) do |acc, el|
  acc << el
end
values.reduce do |acc, el|
  el.method!(acc, foo)
  el
end
values.reduce do |acc, el|
  method!(acc, foo, el)
  el
end
values.reduce(0) do |acc, el|
  acc + el
end
values.reduce(0) do |acc, el|
  acc.method
end
values.reduce(0) do |acc, el|
  method(acc)
end
foo.reduce { |result, key| result[key] }
foo.reduce { |result, key| result.method(key) }
values.reduce(nil) do |result, value|
  break result if something?
  value
end
values.reduce(0) do |acc, el|
  x + el
end
values.reduce(0) do |acc, el|
  x = acc + el
  x
end
values.reduce(0) do |acc, el|
  @var + el
end
values.reduce(0) do |acc, el|
  foo.bar(el)
end
values.reduce(0) do |acc, el|
  self.el
end
values.reduce(0) do |acc, el|
  "#{acc}#{el}"
end
foo.reduce(bar) do |acc, el|
  values.map do |v|
    next el if something?
    el
  end
end
values.reduce do |acc, el|
  acc[el] = true
  acc
end
values.reduce(0) { |acc| acc.foo }
values.reduce(0) { |*x| x[0] + x[1] }
values.reduce(0) { _1 + _2 }
values.inject { |memo, obj| memo << obj }
values.reduce(0) do |acc, el|
  x = acc
  x + el
end
values.reduce(0) do |acc, el|
  next acc if something?
  el + acc
end
