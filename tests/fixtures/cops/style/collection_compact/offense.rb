array.reject(&:nil?)
      ^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `reject(&:nil?)`.
array.reject { |e| e.nil? }
      ^^^^^^^^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `reject { |e| e.nil? }`.
hash.select { |k, v| !v.nil? }
     ^^^^^^^^^^^^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `select { |k, v| !v.nil? }`.
hash.filter! { |k, v| !v.nil? }
     ^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact!` instead of `filter! { |k, v| !v.nil? }`.
hash.reject!(&:nil?)
     ^^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact!` instead of `reject!(&:nil?)`.
arr.grep_v(nil)
    ^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `grep_v(nil)`.
arr.grep_v(NilClass)
    ^^^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `grep_v(NilClass)`.
arr&.reject(&:nil?)
     ^^^^^^^^^^^^^^ Style/CollectionCompact: Use `compact` instead of `reject(&:nil?)`.
