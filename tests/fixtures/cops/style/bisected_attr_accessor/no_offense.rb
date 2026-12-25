class Foo
  attr_reader :bar
  attr_writer :baz
  attr_accessor :qux
  attr_reader :distinct
end
class Vis
  private

  attr_reader :a

  public

  attr_writer :a
end
