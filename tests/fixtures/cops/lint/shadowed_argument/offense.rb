# frozen_string_literal: true

def sh(a)
  a = 42
  ^^^^^^ Lint/ShadowedArgument: Argument `a` was shadowed by a local variable before it was used.
  puts a
end
def sh2(_a)
  _a = 42
  ^^^^^^^ Lint/ShadowedArgument: Argument `_a` was shadowed by a local variable before it was used.
  puts _a
end
def sh4(a)
  a, b = 1, 2
  ^ Lint/ShadowedArgument: Argument `a` was shadowed by a local variable before it was used.
  puts a
end
def s11(y = 1)
        ^^^^^ Lint/ShadowedArgument: Argument `y` was shadowed by a local variable before it was used.
  if x
    y = 1
  end
  y = 42
  puts y
end
def s16(a)
  a, b = c
  ^^^^^^^^ Lint/ShadowedArgument: Argument `a` was shadowed by a local variable before it was used.
  puts a
end
foo do |a|
  a = 1
  ^^^^^ Lint/ShadowedArgument: Argument `a` was shadowed by a local variable before it was used.
  puts a
end
