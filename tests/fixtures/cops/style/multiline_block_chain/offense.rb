something.map do
  [1, 2, 3]
end.map do
^ Style/MultilineBlockChain: Avoid multi-line chains of blocks.
  1
end

something.select do
  true
end.map do
^ Style/MultilineBlockChain: Avoid multi-line chains of blocks.
  false
end

something.each do
  1
end.reduce(0) do |sum, x|
^ Style/MultilineBlockChain: Avoid multi-line chains of blocks.
  sum + x
end

something.map do
  [1, 2, 3]
end.reduce(0) { |sum, x| sum + x }
^ Style/MultilineBlockChain: Avoid multi-line chains of blocks.
