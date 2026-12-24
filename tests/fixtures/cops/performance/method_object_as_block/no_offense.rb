array.map { |x| do_something(x) }
[1, 2, 3].each { |x| out.puts(x) }
array.map(&:do_something)
