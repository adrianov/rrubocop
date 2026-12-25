{a: 1, b: 2}.each_with_object({}) { |(k, v), memo| memo[k] = foo(v) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformValues: Prefer `transform_values` over `each_with_object`.
Hash[{a: 1}.collect { |k, v| [k, foo(v)] }]
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformValues: Prefer `transform_values` over `Hash[_.map {...}]`.
{a: 1}.map { |k, v| [k, v * v] }.to_h
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformValues: Prefer `transform_values` over `map {...}.to_h`.
{a: 1}.to_h { |k, v| [k, v * v] }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformValues: Prefer `transform_values` over `to_h {...}`.
{a: 1}&.map { |k, v| [k, foo(v)] }.to_h
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformValues: Prefer `transform_values` over `map {...}.to_h`.
