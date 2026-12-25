collection.each do
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/NumberedParameters: Avoid using numbered parameters for multi-line blocks.
  puts _1
end
h.map do
^^^^^^^^^^^^^^^^^^^^^^ Style/NumberedParameters: Avoid using numbered parameters for multi-line blocks.
  _1
  _2
end
foo.bar do
^^^^^^^^^^^^^^^^^^^^^^^^^ Style/NumberedParameters: Avoid using numbered parameters for multi-line blocks.
  call(_1)
end
