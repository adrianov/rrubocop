expect { order.expire }.to change { order.events }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/AmbiguousBlockAssociation: Parenthesize the param `change { order.events }` to make sure that the block will be associated with the `change` method call.

expect { x }.not_to change { y }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/AmbiguousBlockAssociation: Parenthesize the param `change { y }` to make sure that the block will be associated with the `change` method call.

some_method a { |el| puts el }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/AmbiguousBlockAssociation: Parenthesize the param `a { |el| puts el }` to make sure that the block will be associated with the `a` method call.

foo a, b { |x| x }
^^^^^^^^^^^^^^^^^^ Lint/AmbiguousBlockAssociation: Parenthesize the param `b { |x| x }` to make sure that the block will be associated with the `b` method call.

render json: queries.map do |q|
             ^^^^^^^^^^^ Lint/AmbiguousBlockAssociation: `map` is called without a block because the `do` block binds to `render`. Use braces or extract to a variable.
  q.to_h
end
