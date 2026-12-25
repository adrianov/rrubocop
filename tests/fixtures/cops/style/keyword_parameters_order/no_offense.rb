def ok(second:, first: false, third: 10)
  [second, first]
end

def with_rest(second:, first: false, **opts)
  [second, first]
end

def all_optional(first: false, second: true)
  first
end

def plain(a, b = 1)
  [a, b]
end

do_something do |second:, third: 10, first: false|
  second
end
