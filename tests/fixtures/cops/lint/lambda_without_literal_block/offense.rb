lambda(&proc { do_something })
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/LambdaWithoutLiteralBlock: lambda without a literal block is deprecated; use the proc without lambda instead.
lambda(&Proc.new { do_something })
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/LambdaWithoutLiteralBlock: lambda without a literal block is deprecated; use the proc without lambda instead.
f(lambda(&proc { 1 }))
  ^^^^^^^^^^^^^^^^^^^ Lint/LambdaWithoutLiteralBlock: lambda without a literal block is deprecated; use the proc without lambda instead.
lambda(&method(:require))
^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/LambdaWithoutLiteralBlock: lambda without a literal block is deprecated; use the proc without lambda instead.
