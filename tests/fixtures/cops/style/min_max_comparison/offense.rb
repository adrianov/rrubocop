a > b ? a : b
# rrubocop-expect: 1:0 Style/MinMaxComparison: Use `[a, b].max` instead.
if a > b
  a
else
  b
end
# rrubocop-expect: 2:0 Style/MinMaxComparison: Use `[a, b].max` instead.
