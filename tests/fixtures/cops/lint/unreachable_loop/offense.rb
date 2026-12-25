while x > 0
^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  x += 1
  break
end
items.each do |item|
^^^^^^^^^^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  if something?(item)
    return item
  else
    raise NotFoundError
  end
end
2.times { raise StandardError }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
loop do
^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  case y
  when 1
    return something
  when 2
    break
  else
    throw :exit
  end
end
until x > 0
^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  if x > 0
    break some_value
  else
    raise MyError
  end
end
string.split('-').map { raise StandardError }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
while x > 0
^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  return do_something(value) || break
end
until x > 0
^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  items.each do |item|
    next if item.odd?
    break
  end

  if x > 0
    break some_value
  else
    raise MyError
  end
end
for item in items
^^^^^^^^^^^^^^^^ Lint/UnreachableLoop: This loop will have at most one iteration.
  raise StandardError
end
