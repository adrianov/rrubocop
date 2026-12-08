bar = if foo
        1
      else
        2
      end

if foo
  some_method
  bar = 1
else
  some_other_method
  bar = 2
end

# if/elsif without else is not ConditionalAssignment
base = start
if kind == 'a'
  base = base.where(x: 1)
elsif kind == 'b'
  base = base.where(x: 2)
end
base.done
