hash = {}
hash.merge!(a: 1)
^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = 1` instead of `hash.merge!(a: 1)`.
hash.merge!(a: 1, b: 2)
^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = 1; hash[:b] = 2` instead of `hash.merge!(a: 1, b: 2)`.
hash.merge!({'key' => 'value'})
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash['key'] = 'value'` instead of `hash.merge!({'key' => 'value'})`.
hash.merge!("key": 1)
^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:"key"] = 1` instead of `hash.merge!("key": 1)`.
{}.merge!(a: 1)
^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `{}[:a] = 1` instead of `{}.merge!(a: 1)`.
foo.bar.merge!(a: 1)
^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `foo.bar[:a] = 1` instead of `foo.bar.merge!(a: 1)`.
@hash.merge!(a: 1, b: 2)
^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `@hash[:a] = 1; @hash[:b] = 2` instead of `@hash.merge!(a: 1, b: 2)`.
hash.merge!(a: 1) if cond
^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = 1` instead of `hash.merge!(a: 1)`.
hash.merge!(a: 1, b: 2) if cond
^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = 1; hash[:b] = 2` instead of `hash.merge!(a: 1, b: 2)`.
items.each_with_object({}) { |i, memo| memo.merge!(i => 1) }
                                       ^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `memo[i] = 1` instead of `memo.merge!(i => 1)`.
def update(hash)
  hash.merge!(a: 1)
  ^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = 1` instead of `hash.merge!(a: 1)`.
  hash
end
hash.merge!(a:, b:)
^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `hash[:a] = a; hash[:b] = b` instead of `hash.merge!(a:, b:)`.
@request_params.merge!(lat:, lon:) if lat.present? && lon.present?
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMerge: Use `@request_params[:lat] = lat; @request_params[:lon] = lon` instead of `@request_params.merge!(lat:, lon:)`.
