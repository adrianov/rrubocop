!foo.none?
^^^^^^^^^^^ Style/InverseMethods: Use `any?` instead of inverting `none?`.

!(foo == bar)
^^^^^^^^^^^^^ Style/InverseMethods: Use `!=` instead of inverting `==`.

!foo&.even?
^^^^^^^^^^^ Style/InverseMethods: Use `odd?` instead of inverting `even?`.

!!(foo.select { |x| !x })
   ^^^^^^^^^^^^^^^^^^^^^ Style/InverseMethods: Use `reject` instead of inverting `select`.

foo.select { |f| !f.even? }
^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/InverseMethods: Use `reject` instead of inverting `select`.

foo.reject { |f| f != 7 }
^^^^^^^^^^^^^^^^^^^^^^^^^ Style/InverseMethods: Use `select` instead of inverting `reject`.

foo.select do |f|
^^^^^^^^^^^^^^^^^ Style/InverseMethods: Use `reject` instead of inverting `select`.
  !f.bar?
end
