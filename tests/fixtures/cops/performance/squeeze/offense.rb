str.gsub(/a+/, 'a')
    ^^^^ Performance/Squeeze: Use `squeeze` instead of `gsub`.

str.gsub!(/a+/, 'a')
    ^^^^^ Performance/Squeeze: Use `squeeze!` instead of `gsub!`.
