case y
when 'a'
  1
when 'b'
  2
end
case z
when 1, 2
  x
when 3
  y
end
case w
in A
  y
in A
  z
end
case :sym
when :sym then 1
end
