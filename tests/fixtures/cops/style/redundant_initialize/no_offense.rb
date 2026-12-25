class Foo
  def initialize
    setup
  end
end

class Bar
  def initialize(a)
    super(a)
    setup
  end
end

class Baz
  def initialize(*)
  end
end

class Qux
  def initialize(...)
  end
end

class Quux
  def initialize(b = 1)
  end
end

class Quux2
  def initialize(a, b = 5)
    super
  end
end

class Corge
  def initialize
    # Overriding to negate superclass `initialize` method.
  end
end
