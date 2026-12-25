case country
when 'europe'
  'http://eu.example.com'
when 'america'
  'http://us.example.com'
when 'australia'
  'http://au.example.com'
end
# rrubocop-expect: 1:0 Style/HashLikeCase: Consider replacing `case-when` with a hash lookup.
case n
when :a
  1
when :b
  2
when :c
  3
end
# rrubocop-expect: 9:0 Style/HashLikeCase: Consider replacing `case-when` with a hash lookup.
case x
when 'a'
  1
when 'b'
  2
when 'c'
  3
when 'd'
  4
end
# rrubocop-expect: 17:0 Style/HashLikeCase: Consider replacing `case-when` with a hash lookup.
