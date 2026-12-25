"#{cond ? 'foo' : ''}"
   ^^^^^^^^^^^^^^^^^^^ Style/EmptyStringInsideInterpolation: Do not return empty strings in string interpolation.
"#{cond ? '' : 'foo'}"
   ^^^^^^^^^^^^^^^^^^^ Style/EmptyStringInsideInterpolation: Do not return empty strings in string interpolation.
"#{cond ? nil : 'foo'}"
   ^^^^^^^^^^^^^^^^^^^^ Style/EmptyStringInsideInterpolation: Do not return empty strings in string interpolation.
