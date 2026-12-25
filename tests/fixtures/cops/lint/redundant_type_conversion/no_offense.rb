foo.to_s
foo.bar.to_s
Integer(var, exception: false).to_i
[].map(&:to_s)
Hash[x].to_h { |k, v| [k, v] }
Set[x].to_set(&:foo)
x&.foo.to_s
foo.to_sym
