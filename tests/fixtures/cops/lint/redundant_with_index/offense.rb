ary.each_with_index { |v| v }
    ^^^^^^^^^^^^^^^ Lint/RedundantWithIndex: Use `each` instead of `each_with_index`.
ary.each_with_index do |v|
    ^^^^^^^^^^^^^^^ Lint/RedundantWithIndex: Use `each` instead of `each_with_index`.
  v
end
ary.each.with_index { |v| v }
         ^^^^^^^^^^ Lint/RedundantWithIndex: Remove redundant `with_index`.
ary.each_with_index { _1 }
    ^^^^^^^^^^^^^^^ Lint/RedundantWithIndex: Use `each` instead of `each_with_index`.
