[1, 2, 3].count { |e| e > 2 }
[1, 2, 3].count
Model.select('field AS field_one').count
Model.select(:value).count
array.select { |e| e > 2 }.count { |e| e.odd? }
array.select(&:value).count(1)
array.select.count
array.select { }.size
array.select(1) { |e| e }.size
array.map(&:value).size
items.size { |x| x > 1 }
foo { array.select { |e| e > 2 }.size }
foo { |x| array.select { |e| e > 2 }.size }
