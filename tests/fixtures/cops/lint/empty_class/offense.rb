class Foo
^^^^^^^^^ Lint/EmptyClass: Empty class detected.
end
class Bar
  class << self
  ^^^^^^^^^^^^^ Lint/EmptyClass: Empty metaclass detected.
  end
end
class << obj
^^^^^^^^^^^^ Lint/EmptyClass: Empty metaclass detected.
end
