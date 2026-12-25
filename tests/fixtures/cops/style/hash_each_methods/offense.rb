hash.keys.each { |k| p k }
     ^^^^^^^^ Style/HashEachMethods: Use `each_key` instead of `keys.each`.
hash.values.each { |v| p v }
     ^^^^^^^^^^ Style/HashEachMethods: Use `each_value` instead of `values.each`.
hash.each { |k, unused_value| p k }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashEachMethods: Use `each_key` instead of `each` and remove the unused `unused_value` block argument.
hash.each { |unused_key, v| p v }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashEachMethods: Use `each_value` instead of `each` and remove the unused `unused_key` block argument.
hash.keys.each(&:sym)
     ^^^^^^^^ Style/HashEachMethods: Use `each_key` instead of `keys.each`.
hash.values.each(&:sym)
     ^^^^^^^^^^ Style/HashEachMethods: Use `each_value` instead of `values.each`.
