str.match?(/ab/)
^^^^^^^^^^^^^^^^ Performance/StringInclude: Use `String#include?` instead of a regex match with literal-only pattern.

/ab/.match?(str)
^^^^^^^^^^^^^^^^ Performance/StringInclude: Use `String#include?` instead of a regex match with literal-only pattern.

str =~ /ab/
^^^^^^^^^^ Performance/StringInclude: Use `String#include?` instead of a regex match with literal-only pattern.

str !~ /ab/
^^^^^^^^^^ Performance/StringInclude: Use `!String#include?` instead of a regex match with literal-only pattern.
