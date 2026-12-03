do_something if str.match(/regex/)
                ^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.

do_something unless str.match('regex')
                    ^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.

while regex.match('str')
      ^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.
  do_something
end

/regex/.match(str)
^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.

'str'.match(/regex/)
^^^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.

def foo
  str.match(/regex/)
  ^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.
  true
end

case str.match(/regex/)
     ^^^^^^^^^^^^^^^^^^ Performance/RedundantMatch: Use `=~` in places where the `MatchData` returned by `#match` will not be used.
when 1 then 2
end
