something.map(&:upcase)
something.map { |s| s.upcase(1) }
something.map { |s, t| s.upcase }
define_method(:foo) { |foo| foo.bar }
{}.select { |k| k.even? }
