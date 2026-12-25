value = if condition
  compute
else
  other
end

value = if condition
  value
else
  compute
  extra
end

value = if condition
  value
elsif other
  value
else
  compute
end

item.value = if condition
  item.value
else
  compute
end
