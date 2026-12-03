string =~ /\Astring\z/
# rrubocop-expect: 1:0 Style/ExactRegexpMatch: Use `string == 'string'`.
string !~ /\Afoo\z/
# rrubocop-expect: 2:0 Style/ExactRegexpMatch: Use `string != 'foo'`.
