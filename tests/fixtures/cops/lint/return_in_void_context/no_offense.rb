def initialize
  foo
  return if bar?
  baz
end
def foo=(bar)
  return
end
def regular
  return 42
end
class C
  def initialize
    x = lambda { return 1 }
    y = define_method(:z) { return 2 }
  end
end
