if foo == bar
^^ Style/IfWithBooleanLiteralBranches: Remove redundant `if` with boolean literal branches.
  true
else
  false
end

foo == bar ? true : false
           ^^^^^^^^^^^^^^^ Style/IfWithBooleanLiteralBranches: Remove redundant ternary operator with boolean literal branches.
