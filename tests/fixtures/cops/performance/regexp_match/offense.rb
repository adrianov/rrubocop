if x =~ /re/
   ^ Performance/RegexpMatch: Use `match?` instead of `=~` when `MatchData` is not used.
end

if x.match(/re/)
   ^ Performance/RegexpMatch: Use `match?` instead of `match` when `MatchData` is not used.
