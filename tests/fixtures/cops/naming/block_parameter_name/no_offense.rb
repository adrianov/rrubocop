result = list.map do |value, index|
  value + index
end
items.each { |item| item }
rows.group_by { |_row, i| i }
ignored { |_| 1 }
foo { |acc, el; tmp| acc + el }
q ->(callback) { callback }
x { |num1| num1 }
data.each_with_object({}) { |(key, val), memo| memo[key] = val }
