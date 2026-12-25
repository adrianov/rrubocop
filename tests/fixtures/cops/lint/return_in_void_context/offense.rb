def initialize
  foo
  return :qux if bar?
  ^^^^^^ Lint/ReturnInVoidContext: Do not return a value in `initialize`.
  baz
end
def foo=(bar)
  return 42
  ^^^^^^ Lint/ReturnInVoidContext: Do not return a value in `foo=`.
end
class C
  def initialize
    return 1
    ^^^^^^ Lint/ReturnInVoidContext: Do not return a value in `initialize`.
  end
end
