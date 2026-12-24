[1, 2, 3].sum
[1, 2, 3].sum(10)
[].reduce(:+)
[1, 2, 3].reduce { |acc, elem| acc * elem }
[1, 2, 3].map(&:count).sum { |elem| elem ** 2 }
[1, 2, 3].map(&:count).sum(&:count)
