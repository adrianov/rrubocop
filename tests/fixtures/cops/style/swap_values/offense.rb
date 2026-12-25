# frozen_string_literal: true

tmp = x
^ Style/SwapValues: Replace this and assignments at lines 4 and 5 with `x, y = y, x`.
x = y
y = tmp

@t = @x
^ Style/SwapValues: Replace this and assignments at lines 8 and 9 with `@x, @y = @y, @x`.
@x = @y
@y = @t
