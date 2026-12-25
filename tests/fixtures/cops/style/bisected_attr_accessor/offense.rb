class Foo
  attr_reader :bar, :baz
              ^^^^ Style/BisectedAttrAccessor: Combine both accessors into `attr_accessor :bar`.
  attr_writer :bar, :qux
              ^^^^ Style/BisectedAttrAccessor: Combine both accessors into `attr_accessor :bar`.
end
class Qux
  attr :a
       ^^ Style/BisectedAttrAccessor: Combine both accessors into `attr_accessor :a`.
  attr_writer :a
              ^^ Style/BisectedAttrAccessor: Combine both accessors into `attr_accessor :a`.
end
