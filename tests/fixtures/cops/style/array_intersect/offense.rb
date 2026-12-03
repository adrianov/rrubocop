(array1 & array2).any?
^ Style/ArrayIntersect: Use `array1.intersect?(array2)` instead of `(array1 & array2).any?`.

array1.intersection(array2).empty?
^ Style/ArrayIntersect: Use `!array1.intersect?(array2)` instead of `array1.intersection(array2).empty?`.

array1.any? { |elem| array2.member?(elem) }
^ Style/ArrayIntersect: Use `array1.intersect?(array2)` instead of `array1.any? { |elem| array2.member?(elem) }`.