something.map { |x| [x, x.to_s] }
something.to_h { |x| [x, 1] }
something.map { |x| x + 1 }.to_s
something.each_with_object({}) { |x, h| h[x] = 1 }
something.map { |x| x }.each_with_object({})
foo = 1
foo.to_h
