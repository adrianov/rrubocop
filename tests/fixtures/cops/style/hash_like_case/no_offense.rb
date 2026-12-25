case country
when 'europe'
  'http://eu.example.com'
when 'america'
  'http://us.example.com'
end
case n
when :a
  1
when :b
  2
end
case n
when :a
  1
when :b
  2
when :c
  compute
end
case n
when :a then 1
when :b then 'x'
when :c then 3
end
case n
when :a, :b
  1
when :c
  2
when :d
  3
end
case n
when :a then 1
when :b then 2
when :c then 3
else
  4
end
case n
when :a
  foo.bar
when :b
  foo.baz
when :c
  foo.qux
end
case
when :a
  1
when :b
  2
when :c
  3
end
