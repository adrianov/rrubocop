[].select { |item| true }.first
   ^^^^^^ Performance/Detect: Use `find` instead of `select.first`.

[].select { |item| true }.last
   ^^^^^^ Performance/Detect: Use `reverse.find` instead of `select.last`.

[].find_all { |item| true }.first
   ^^^^^^^^ Performance/Detect: Use `find` instead of `find_all.first`.

[].filter { |item| true }.first
   ^^^^^^ Performance/Detect: Use `find` instead of `filter.first`.

[].filter { |item| true }[0]
   ^^^^^^ Performance/Detect: Use `find` instead of `filter[0]`.

[].filter { |item| true }[-1]
   ^^^^^^ Performance/Detect: Use `reverse.find` instead of `filter[-1]`.

[].select(&:foo).first
   ^^^^^^ Performance/Detect: Use `find` instead of `select.first`.

[].filter(&:foo).last
   ^^^^^^ Performance/Detect: Use `reverse.find` instead of `filter.last`.

[].select(&:foo)[0]
   ^^^^^^ Performance/Detect: Use `find` instead of `select[0]`.

[].select(&:foo)[-1]
   ^^^^^^ Performance/Detect: Use `reverse.find` instead of `select[-1]`.

select { |item| true }.first
^^^^^^ Performance/Detect: Use `find` instead of `select.first`.

[]&.select { |item| true }.first
    ^^^^^^ Performance/Detect: Use `find` instead of `select.first`.

# Outer named params; nested `_1` must not suppress Detect.
[].select { |item| item.map { _1.foo } }.first
   ^^^^^^ Performance/Detect: Use `find` instead of `select.first`.
