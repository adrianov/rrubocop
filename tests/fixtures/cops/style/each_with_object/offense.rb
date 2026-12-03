[].inject({}) { |a, e| a }
# rrubocop-expect: 1:3 Style/EachWithObject: Use `each_with_object` instead of `inject`.
[1, 2].reduce({}) do |h, i|
  h[i] = i
  h
end
# rrubocop-expect: 2:7 Style/EachWithObject: Use `each_with_object` instead of `reduce`.
