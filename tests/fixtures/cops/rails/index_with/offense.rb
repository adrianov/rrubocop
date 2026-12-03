x.each_with_object({}) { |el, h| h[el] = foo(el) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/IndexWith: Prefer `index_with` over `each_with_object`.
