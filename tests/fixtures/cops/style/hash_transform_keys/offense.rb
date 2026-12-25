{a: 1, b: 2}.each_with_object({}) { |(k, v), memo| memo[foo(k)] = v }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformKeys: Prefer `transform_keys` over `each_with_object`.
Hash[{a: 1}.collect { |k, v| [foo(k), v] }]
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformKeys: Prefer `transform_keys` over `Hash[_.map {...}]`.
{a: 1}.map { |k, v| [k.to_s, v] }.to_h
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformKeys: Prefer `transform_keys` over `map {...}.to_h`.
{a: 1}.to_h { |k, v| [k.to_s, v] }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/HashTransformKeys: Prefer `transform_keys` over `to_h {...}`.
{a: 1}.each_with_object({}) do |(k, v), memo|
# rrubocop-expect: 5:0 Style/HashTransformKeys: Prefer `transform_keys` over `each_with_object`.
  memo[k.upcase] = v
end
