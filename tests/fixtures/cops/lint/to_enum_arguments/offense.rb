# frozen_string_literal: true

def m1(x, y = 1)
  return to_enum(__callee__, x)
         ^^^^^^^^^^^^^^^^^^^^^ Lint/ToEnumArguments: Ensure you correctly provided all the arguments.
end
def m5(x)
  to_enum(:m5)
  ^^^^^^^^^^^^ Lint/ToEnumArguments: Ensure you correctly provided all the arguments.
end
