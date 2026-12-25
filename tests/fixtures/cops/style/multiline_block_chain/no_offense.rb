something.map do
  [1, 2, 3]
end

something.map { [1, 2, 3] }.map { |x| x }

something.map { [1, 2, 3] }.reduce(0) do
  sum = 0
end

something.map { |x| x * 2 }.map do |y|
  y.to_s
end
