array.map(&method(:do_something))
          ^^^^^^^^^^^^^^^^^^^^^^ Performance/MethodObjectAsBlock: Use block explicitly instead of block-passing a method object.

[1, 2, 3].each(&out.method(:puts))
               ^^^^^^^^^^^^^^^^^ Performance/MethodObjectAsBlock: Use block explicitly instead of block-passing a method object.
