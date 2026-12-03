def foo(a = 1, b, c)
        ^^^^^ Style/OptionalArguments: Optional arguments should appear at the end of the argument list.
end

def self.bar(x = 1, y)
             ^^^^^ Style/OptionalArguments: Optional arguments should appear at the end of the argument list.
end
