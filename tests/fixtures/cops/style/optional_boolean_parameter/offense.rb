def some_method(bar = false)
                ^^^^^^^^^^^ Style/OptionalBooleanParameter: Prefer keyword arguments for arguments with a boolean default value; use `bar: false` instead of `bar = false`.
  puts bar
end
def other(bar = true, baz = 1, qux = 'x')
          ^^^^^^^^^^ Style/OptionalBooleanParameter: Prefer keyword arguments for arguments with a boolean default value; use `bar: true` instead of `bar = true`.
end
def self.meth(bar = false)
              ^^^^^^^^^^^ Style/OptionalBooleanParameter: Prefer keyword arguments for arguments with a boolean default value; use `bar: false` instead of `bar = false`.
end
def kw(positional = true, opt: false)
       ^^^^^^^^^^^^^^^^^ Style/OptionalBooleanParameter: Prefer keyword arguments for arguments with a boolean default value; use `positional: true` instead of `positional = true`.
end
