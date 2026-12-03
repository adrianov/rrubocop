class SomeClass
  EXPIRED_AT = 1.week.since
  ^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/RelativeDateConstant: Do not assign `since` to constants as it will be evaluated only once.
end
