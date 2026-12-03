'abc'.gsub('b', 'd')
      ^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.

'abc'.gsub!('b', 'd')
      ^^^^^ Performance/StringReplacement: Use `tr!` instead of `gsub!`.

'abc'.gsub('a', '')
      ^^^^ Performance/StringReplacement: Use `delete` instead of `gsub`.

'abc'.gsub!('a', '')
      ^^^^^ Performance/StringReplacement: Use `delete!` instead of `gsub!`.

'abc'.gsub(/a/, 'd')
      ^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.

'abc'.gsub(/a/, '')
      ^^^^ Performance/StringReplacement: Use `delete` instead of `gsub`.

'abc'.gsub(/\n/, ' ')
      ^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.

'abc'.gsub(Regexp.new('a'), 'd')
      ^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.

'abc'.gsub(Regexp.compile(/a/), '')
      ^^^^ Performance/StringReplacement: Use `delete` instead of `gsub`.

str.gsub('"', "'")
    ^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.

gsub('a', 'b')
^^^^ Performance/StringReplacement: Use `tr` instead of `gsub`.
