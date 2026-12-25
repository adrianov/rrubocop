case y
when 'a', 'b'
  1
when 'a'
     ^ Lint/DuplicateCaseCondition: Duplicate `when` condition detected.
  2
end
case z
when 1
  x
when 2, 1
        ^ Lint/DuplicateCaseCondition: Duplicate `when` condition detected.
  y
end
