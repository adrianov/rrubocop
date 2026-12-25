class Foo
  include Bar
end

module Foo
  extend Bar
end

class Foo < Bar
  prepend Baz
end

class Foo
  def some_method
    include Bar
  end
end

while foo
  include Bar
end

module Foo
  def self.some_method
    prepend Bar
  end
end
