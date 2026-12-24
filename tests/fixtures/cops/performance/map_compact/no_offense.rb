ary.filter_map(&:foo)
ary.map(&:foo).compact!
ary.compact.map(&:foo)
ary.map { it&.foo }.compact
ary.map { _1&.foo }.compact
