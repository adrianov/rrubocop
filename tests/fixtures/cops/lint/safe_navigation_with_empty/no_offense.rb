return if foo && foo.empty?
return if foo.empty? && bar
x = foo&.empty?
if bar&.baz
  1
end
return if 'x'.empty?
