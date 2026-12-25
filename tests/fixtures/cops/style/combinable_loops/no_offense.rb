items.each do |item|
  do_something(item)
end
items.map { |i| i.to_s }
other.each { |x| x.run }
items.each_slice(2) { |s| p s }
items.each_slice(3) { |s| p s }
items.each { |x| x }
items.each { |x| x } if ready
def looped
  items.each { |x| x }
end
