foo if a == 'a' || b == 'b'
foo if a == 'a' || a == b
foo if a == 'a' || b == 'c' || c == 'd'
foo if a == b.lightweight? || a == b.heavyweight?
foo if a == 'a' && a == 'b'
foo if a != 'a' || a != 'b'
foo if %w(a b).include?(a)
foo if a == 'a' || a == b || c == 'd'
