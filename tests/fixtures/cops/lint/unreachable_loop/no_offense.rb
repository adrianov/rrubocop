while x > 0
  do_something(node)
  node = node.parent
end
while x > 0
  if condition
    break
  elsif other_condition
    raise MyError
  end
end
while x > 0
  case x
  when 1
    break
  end
end
while x > 0
  next if x.odd?
  x += 1
  break
end
while x > 0
  redo if x.odd?

  case x
  when 1
    break
  else
    raise MyError
  end
end
exactly(2).times { raise StandardError }
exactly(2).times.with(x) { raise StandardError }
string.each_char { |c| puts c }
x.each { |i| next if i.odd?; puts i }
loop { do_something }
while x > 0
  if y
    next if something
    break
  else
    break
  end
end
[nil].each do |value|
  return do_something(value) || next
end
[1].each { |i| break if i > 2 }
2.times { |i| puts i }
items.each do |item|
  next if item.odd?
  do_something(item)
end
while x > 0
  if y
    break
  else
    do_something
  end
end
