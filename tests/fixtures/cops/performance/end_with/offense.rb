'abc'.match?(/bc\z/)
^^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

'abc'.match(/bc\z/)
^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

'abc' =~ /bc\z/
^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

/bc\z/.match?('abc')
^^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

/bc\z/.match('abc')
^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

/bc\z/ =~ 'abc'
^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

str.match?(/\.rb\z/)
^^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.

str&.match?(/bc\z/)
^^^^^^^^^^^^^^^^^^^ Performance/EndWith: Use `String#end_with?` instead of a regex match anchored to the end of the string.
