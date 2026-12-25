x.count.positive?
  ^^^^^^^^^^^^^ Style/CollectionQuerying: Use `any?` instead.
x.count > 0
  ^^^^^^^^^ Style/CollectionQuerying: Use `any?` instead.
x.count != 0
  ^^^^^^^^^^ Style/CollectionQuerying: Use `any?` instead.
x.count.zero?
  ^^^^^^^^^^^ Style/CollectionQuerying: Use `none?` instead.
x.count == 0
  ^^^^^^^^^^ Style/CollectionQuerying: Use `none?` instead.
x.count == 1
  ^^^^^^^^^^ Style/CollectionQuerying: Use `one?` instead.
x.count(&:foo?).positive?
  ^^^^^^^^^^^^^^^^^^^^^^^ Style/CollectionQuerying: Use `any?` instead.
x.count { |i| i.foo? }.positive?
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/CollectionQuerying: Use `any?` instead.
