x.index_by { |el| foo(el) }
x.each_with_object({}) { |el, h| h[el.to_sym] = foo(el) }
x.each_with_object({}) { |el, h| h[el] = el }
