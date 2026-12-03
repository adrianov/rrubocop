def method(&block)
  block.call
  ^^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `block.call`.
end

def another(&func)
  func.call 1, 2, 3
  ^^^^^^^^^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `func.call`.
end

def with_parens(&block)
  block.call(1, 2)
  ^^^^^^^^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `block.call`.
end

def short_call(&block)
  block.(1)
  ^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `block.call`.
end

def self.singleton(a, &blk)
  puts blk.call(a)
       ^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `blk.call`.
end

def nested(&block)
  items.each do |item|
    block.call(item)
    ^^^^^^^^^^^^^^^^ Performance/RedundantBlockCall: Use `yield` instead of `block.call`.
  end
end
