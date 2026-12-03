x.index_with { |el| foo(el) }
x.each_with_object({}) { |el, h| h[foo(el)] = el }
x.each_with_object({}) { |el, h| h[el] = el }
