('a'..'z').include?('b')
           ^^^^^^^^ Performance/RangeInclude: Use `Range#cover?` instead of `Range#include?`.

('a'..'z').member?('b')
           ^^^^^^^ Performance/RangeInclude: Use `Range#cover?` instead of `Range#member?`.

(1...10).include?(x)
         ^^^^^^^^ Performance/RangeInclude: Use `Range#cover?` instead of `Range#include?`.

(1..).include?(x)
      ^^^^^^^^ Performance/RangeInclude: Use `Range#cover?` instead of `Range#include?`.

(a..b)&.include?(x)
        ^^^^^^^^ Performance/RangeInclude: Use `Range#cover?` instead of `Range#include?`.
