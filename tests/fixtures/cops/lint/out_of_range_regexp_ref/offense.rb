/(foo)bar/ =~ 'foobar'
puts $2
     ^ Lint/OutOfRangeRegexpRef: $2 is out of range (1 regexp capture group detected).
/(a)(b)/ =~ s
$3
^ Lint/OutOfRangeRegexpRef: $3 is out of range (2 regexp capture groups detected).
/foobar/ =~ s
$1
^ Lint/OutOfRangeRegexpRef: $1 is out of range (no regexp capture groups detected).
/(?<n>z)/ =~ s
$2
^ Lint/OutOfRangeRegexpRef: $2 is out of range (1 regexp capture group detected).
str.match(/(ab)(cd)/)
$3
^ Lint/OutOfRangeRegexpRef: $3 is out of range (2 regexp capture groups detected).
case v
when /(a)/ then $2
                ^ Lint/OutOfRangeRegexpRef: $2 is out of range (1 regexp capture group detected).
end
foo = /(x)(y)(z)/.match(s)
$4
^ Lint/OutOfRangeRegexpRef: $4 is out of range (3 regexp capture groups detected).
/(a)/ =~ s
$10
^ Lint/OutOfRangeRegexpRef: $10 is out of range (1 regexp capture group detected).
