'abc'.match?(/\Aab/)
^^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

'abc'.match(/\Aab/)
^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

'abc' =~ /\Aab/
^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

/\Aab/.match?('abc')
^^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

/\Aab/.match('abc')
^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

/\Aab/ =~ 'abc'
^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

str.match?(/\Aprefix\./)
^^^^^^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.

str&.match?(/\Aab/)
^^^^^^^^^^^^^^^^^^^ Performance/StartWith: Use `String#start_with?` instead of a regex match anchored to the beginning of the string.
