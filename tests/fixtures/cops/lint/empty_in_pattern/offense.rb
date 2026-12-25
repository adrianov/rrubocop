case value
in [a]
  do_something
in [a, b]
^^^^^^^^^ Lint/EmptyInPattern: Avoid `in` branches without a body.
end
