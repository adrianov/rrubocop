x == 0.1
^^^^^^^^^ Lint/FloatComparison: Avoid equality comparisons of floats as they are unreliable.
0.2 != x
^^^^^^^^^ Lint/FloatComparison: Avoid inequality comparisons of floats as they are unreliable.
x.to_f == 0.5
^^^^^^^^^^^^^ Lint/FloatComparison: Avoid equality comparisons of floats as they are unreliable.
x.eql?(1.0)
^^^^^^^^^^^ Lint/FloatComparison: Avoid equality comparisons of floats as they are unreliable.
case v
when 1.0
     ^^^ Lint/FloatComparison: Avoid float literal comparisons in case statements as they are unreliable.
  a
end
