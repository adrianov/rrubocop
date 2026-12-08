something.map(&:upcase)
something.map { |s| s.upcase(1) }
something.map { |s, t| s.upcase }
define_method(:foo) { |foo| foo.bar }
{}.select { |k| k.even? }

# Body call has its own block — not SymbolProc.
form do |f|
  f.inputs do
    f.input :name
  end
end

# Safe navigation is not a plain send in RuboCop's pattern.
items.filter_map { it&.name }

# Nested block on the body call.
rows.transform_values { it.to_h { |a, b| [a, b] } }
