[1, 2, 3].size
^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

[1, 2, 3].length
^^^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

[1, 2, 3].count
^^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

{ a: 1, b: 2 }.size
^^^^^^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

'foo'.size
^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

"foo".length
^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

:foo.size
^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

%w[a b c].size
^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

'foo'.count('o')
^^^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.

x = [1, 2, 3]&.size
    ^^^^^^^^^^^^^^^ Performance/FixedSize: Do not compute the size of statically sized objects.
