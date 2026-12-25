unless !foo
^^^^^^^^^^^^^^^^^^^^^ Style/NegatedUnless: Favor `if` over `unless` for negative conditions.
  bar
end
bar unless !foo
^^^^^^^^^^^^^^^ Style/NegatedUnless: Favor `if` over `unless` for negative conditions.
unless @v
  @v = 1
end
$v = 1 unless $v
unless !(foo || bar)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/NegatedUnless: Favor `if` over `unless` for negative conditions.
  a
end
