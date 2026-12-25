ary.each_with_object([]) { |v| v }
    ^^^^^^^^^^^^^^^^^^^^ Lint/RedundantWithObject: Use `each` instead of `each_with_object`.
ary.each.with_object([]) { |v| v }
         ^^^^^^^^^^^^^^^ Lint/RedundantWithObject: Remove redundant `with_object`.
ary.each_with_object([]) do |v|
    ^^^^^^^^^^^^^^^^^^^^ Lint/RedundantWithObject: Use `each` instead of `each_with_object`.
  v
end
ary.each_with_object([]) { _1 }
    ^^^^^^^^^^^^^^^^^^^^ Lint/RedundantWithObject: Use `each` instead of `each_with_object`.
