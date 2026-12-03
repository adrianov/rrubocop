list = [1, 2, 3]
list.size
foo.size
[1, *foo].size
{ a: 1, **foo }.size
[1, 2, 3].count(1)
[1, 2, 3].count { |x| x > 1 }
"foo#{bar}".size
:"foo#{bar}".size
CONST = [1, 2, 3].size
CONST = { a: 1 }.length
foo { [1, 2, 3].size }
foo { |x| [1, 2, 3].size }
-> { [1, 2, 3].size }
foo([1, 2, 3].size) { |x| x }
[1, 2, 3].first
