if x == 1
  a
elsif x == 2
  b
elsif x == 1
      ^ Lint/DuplicateElsifCondition: Duplicate `elsif` condition detected.
  c
end
if a && b
  x
elsif a && b
      ^ Lint/DuplicateElsifCondition: Duplicate `elsif` condition detected.
  y
else
  z
end
if p
  1
else
  if q
    2
  elsif q
        ^ Lint/DuplicateElsifCondition: Duplicate `elsif` condition detected.
    3
  end
end
