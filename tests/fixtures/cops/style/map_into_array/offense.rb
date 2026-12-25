dest = []
src.each { |e| dest << e * 2 }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
dest

dest = []
src.each do |e|
^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
  dest << e * 2
end
dest

dest = []
src.each { |e| dest.push(e * 2) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
dest

result = []
items.each { |i| result.append(i) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
result

result = []
items.each do |i|
^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
  result.append(i)
end
result

[].tap { |dest| src.each { |e| dest << e * 2 } }
                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.

result = []
result = []
src.each { |e| result << e * 2 }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.

dest = []
src.each { |e| dest << e * 2 }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
dest.upcase

dest = []
src.each { |e| dest << e * 2 }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapIntoArray: Use `map` instead of `each` to map elements into an array.
puts dest
