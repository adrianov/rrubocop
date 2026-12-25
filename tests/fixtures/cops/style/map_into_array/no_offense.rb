src.each { |e| do_something(e) }
src.map { |e| e * 2 }
dest = []
dest << 1
src.each { |e| dest << e * 2 }
result = []
other = []
result.each { |i| i.to_s }
items.each { |i| result << i; puts i }
result = []
result
puts result
items.each { |i| result << i }
src.each do |e|
  result = []
  result << e
end
dest = build
src.each { |e| dest << e * 2 }
result = {}
src.each { |e| result[e] = 1 }
