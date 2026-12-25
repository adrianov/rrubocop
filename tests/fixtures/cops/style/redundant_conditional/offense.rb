x = y == 1 ? true : false
    ^^^^^^^^^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `y == 1`.

x = !(y == 1) ? true : false
    ^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `!(y == 1)`.

if y == 1
  true
else
  false
end
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantConditional: This conditional expression can just be replaced by `y == 1`.
