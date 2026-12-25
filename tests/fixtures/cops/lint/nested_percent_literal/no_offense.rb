%w[a b c]
%i[x y]
%W(a #{b})
[:name, :content]
[1, 2]
attributes = {
  valid_attributes: %i[name content],
  nested_attributes: [:name, :content, %i[incorrectly nested]]
}
%q(x)
