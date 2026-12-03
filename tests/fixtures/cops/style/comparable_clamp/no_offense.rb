if x < low
  y
elsif high < x
  high
else
  x
end
x.clamp(low, high)