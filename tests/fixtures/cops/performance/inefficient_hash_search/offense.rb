{ a: 1, b: 2 }.keys.include?(:a)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/InefficientHashSearch: Use `#key?` instead of `#keys.include?`.

{ a: 1, b: 2 }.values.include?(2)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/InefficientHashSearch: Use `#value?` instead of `#values.include?`.

h = {}
h.keys.include?(:a)
^^^^^^^^^^^^^^^^^^^ Performance/InefficientHashSearch: Use `#key?` instead of `#keys.include?`.

h&.values&.include?(1)
^^^^^^^^^^^^^^^^^^^^^^ Performance/InefficientHashSearch: Use `#value?` instead of `#values.include?`.

foo.bar.keys.include?(key)
^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/InefficientHashSearch: Use `#key?` instead of `#keys.include?`.
