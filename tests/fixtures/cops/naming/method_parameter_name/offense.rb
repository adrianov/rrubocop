def m(varOne)
      ^^^^^^ Naming/MethodParameterName: Only use lowercase characters for method parameter.
  varOne
end
def n(a)
      ^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.
  a
end
def p(x1)
      ^^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.
  x1
end
def t(*ab, **cd)
      ^^^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.
           ^^^^ Naming/MethodParameterName: Method parameter must be at least 3 characters long.
  1
end
class X
  def self.bar(varTwo)
               ^^^^^^^ Naming/MethodParameterName: Only use lowercase characters for method parameter.
    varTwo
  end
end
