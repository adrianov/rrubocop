list.sort { |a, b| a <=> b }.first
list.sort.first(2)
list.min
list.sort.each { |x| use(x) }
list.min_by { |x| x.rank }
list.sort.second
