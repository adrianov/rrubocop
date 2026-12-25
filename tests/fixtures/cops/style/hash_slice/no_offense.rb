{foo: 1, bar: 2}.slice(:bar)
{foo: 1, bar: 2}.select { |k, v| k != :bar }
{foo: 1, bar: 2}.reject { |k, v| k == :bar }
{foo: 1, bar: 2}.select { |k, v| k.include?(:bar) }
{foo: 1, bar: 2}.select { |k, v| k.in?(%i[bar]) }
{foo: 1, bar: 2}.reject { |k, v| k.exclude?(:bar) }
{foo: 1, bar: 2}.select { |k, v| (1..5).include?(k) }
{foo: 1, bar: 2}.select { |k, v| k == :bar && v == 1 }
{foo: 1, bar: 2}.select { |k, v| k == other }
{foo: 1, bar: 2}.select { |k, v| v == :bar }
{foo: 1, bar: 2}.each { |k, v| p k }
