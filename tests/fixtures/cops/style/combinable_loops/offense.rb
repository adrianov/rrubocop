items.each do |item|
  do_something(item)
end

items.each do |item|
^^^^^^^^^^^^^^^^^^^^ Style/CombinableLoops: Combine this loop with the previous loop.
  do_something_else(item)
end
for item in items do
  a(item)
end
for item in items do
^^^^^^^^^^^^^^^^^^^^^^^^ Style/CombinableLoops: Combine this loop with the previous loop.
  b(item)
end
