origin == '*' ? origin : origin
                ^^^^^^ Style/IdenticalConditionalBranches: Move `origin` out of the conditional.
                         ^^^^^^ Style/IdenticalConditionalBranches: Move `origin` out of the conditional.

if something
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
else
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
end

if something
  method_call_here(1, 2, 3)
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
else
  1 + 2 + 3
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
end

if something
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
  method_call_here(1, 2, 3)
else
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
  1 + 2 + 3
end

case foo
when 1
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
when 2
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
else
  do_x
  ^^^^ Style/IdenticalConditionalBranches: Move `do_x` out of the conditional.
end
