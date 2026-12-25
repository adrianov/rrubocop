{a: 1, b: 2}.each_with_object({}) { |(k, v), memo| memo[k] = v }
{a: 1, b: 2}.each_with_object({}) { |(k, v), memo| memo[foo(v)] = v }
{a: 1, b: 2}.each_with_object([]) { |(k, v), memo| memo << k }
{a: 1, b: 2}.map { |k, v| [k, v * v] }.to_h
{a: 1, b: 2}.map { |k, v| [k, v] }.to_h
{a: 1}.to_h { |k, v| [k, foo(v)] }
Hash[{a: 1}.map { |k, v| [k, foo(v)] }]
[1, 2].map { |x| [x, x * 2] }.to_h
{a: 1}.each_with_index.to_h { |k, v| [k, v] }
{a: 1}.zip([1]).to_h { |k, v| [k, v] }
{a: 1}.transform_keys { |k| k.to_s }
{a: 1}.to_h { |k, v| [foo(k)] }
