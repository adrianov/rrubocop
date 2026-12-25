class Foo
  def initialize; end
  ^^^^^^^^^^^^^^^^^^^ Style/RedundantInitialize: Remove unnecessary empty `initialize` method.
end

class Bar
  def initialize
  ^^^^^^^^^^^^^^ Style/RedundantInitialize: Remove unnecessary empty `initialize` method.
  end
end

class Baz
  def initialize(a, b)
  ^^^^^^^^^^^^^^^^^^^^ Style/RedundantInitialize: Remove unnecessary `initialize` method.
    super(a, b)
  end
end

class Qux
  def initialize(a)
  ^^^^^^^^^^^^^^^^^^ Style/RedundantInitialize: Remove unnecessary `initialize` method.
    super(a)
  end
end

class Corge
  def initialize(a)
  ^^^^^^^^^^^^^^^^^^ Style/RedundantInitialize: Remove unnecessary `initialize` method.
    super
  end
end
