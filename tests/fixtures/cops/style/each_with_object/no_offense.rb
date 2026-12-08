array.reduce(0) { |a, e| a }
[].inject({}) do |a, e|
  a + e
end
# single block param — must not panic (then_some used to index ids[1] eagerly)
hash.inject({}) { |memo| memo }
