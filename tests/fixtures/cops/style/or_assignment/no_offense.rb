name ||= 'v'
name = y ? y : 'v'
x = x ? y : x
x = x ? x : y ? y : z
name = 'x' unless other
unless other
  name = 'x'
end
unless name
  name = 'x'
  other_call
end
Foo::BAR = Foo::BAR ? Foo::BAR : 1
x = 1
