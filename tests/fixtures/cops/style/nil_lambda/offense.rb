-> { nil }
^^^^^^^^^^ Style/NilLambda: Use an empty lambda instead of always returning nil.
lambda { nil }
^^^^^^^^^^^^^^ Style/NilLambda: Use an empty lambda instead of always returning nil.
lambda do
^^^^^^^^^^^^^^^^^^^^^^^^ Style/NilLambda: Use an empty lambda instead of always returning nil.
  next nil
end
proc { nil }
^^^^^^^^^^^^ Style/NilLambda: Use an empty proc instead of always returning nil.
Proc.new { break nil }
^^^^^^^^^^^^^^^^^^^^^^ Style/NilLambda: Use an empty proc instead of always returning nil.
-> { return nil }
^^^^^^^^^^^^^^^^^ Style/NilLambda: Use an empty lambda instead of always returning nil.
