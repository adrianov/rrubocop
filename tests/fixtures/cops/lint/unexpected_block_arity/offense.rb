values.reduce { }
^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 0.
values.reduce { |a| a }
^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.reduce { |a, k: 1| a }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.reduce { |(a, b)| a }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.reduce { |a = 1| a }
^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.reduce { |a; b| a }
^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.reduce { _1 }
^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `reduce` expects at least 2 positional arguments, got 1.
values.min { |a| a }
^^^^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `min` expects at least 2 positional arguments, got 1.
values.inject { }
^^^^^^^^^^^^^^^^^ Lint/UnexpectedBlockArity: `inject` expects at least 2 positional arguments, got 0.
