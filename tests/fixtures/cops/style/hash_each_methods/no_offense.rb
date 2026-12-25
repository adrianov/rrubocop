hash.each_key { |k| p k }
hash.each_value { |v| p v }
hash.each { |k, v| p k; p v }
hash.each { |(k, v)| p k }
[1, 2].keys.each { |k| p k }
[1, 2].each { |x, unused| p x }
nil.keys.each { |k| p k }
'foo'.each_char.each { |c| p c }
hash.sort.each { |k, v| p k }
Thread.current.keys.each { |k| p k }
hash.each { |k, v| hash[k] = v }
foo.each { p _1 }
