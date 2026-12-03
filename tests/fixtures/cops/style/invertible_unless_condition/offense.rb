foo unless !bar
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if bar` over `unless !bar`.
foo unless x != y
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if x == y` over `unless x != y`.
foo unless x >= 10
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if x < 10` over `unless x >= 10`.
foo unless x.even?
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if x.odd?` over `unless x.even?`.
foo unless x != y || x.even?
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if x == y && x.odd?` over `unless x != y || x.even?`.
unless ::Exchanger::MARKET_ORDER_TYPES.include?(type)
^^^^^^ Style/InvertibleUnlessCondition: Prefer `if ::Exchanger::MARKET_ORDER_TYPES.exclude?(type)` over `unless ::Exchanger::MARKET_ORDER_TYPES.include?(type)`.
  :price_not_allowed
end
foo unless (x.any?)
    ^^^^^^ Style/InvertibleUnlessCondition: Prefer `if (x.none?)` over `unless (x.any?)`.
unless CONST < OTHER
^^^^^^ Style/InvertibleUnlessCondition: Prefer `if CONST >= OTHER` over `unless CONST < OTHER`.
  :skip
end
