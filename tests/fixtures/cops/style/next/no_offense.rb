[1, 2].each { |a| puts a if a == 1 }
[1, 2].each do |a|
  if a == 1
    puts a
  else
    puts b
  end
end