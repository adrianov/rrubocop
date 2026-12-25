class Foo
  include Bar, Qux
  ^^^^^^^^^^^^^^^^ Style/MixinGrouping: Put `include` mixins in separate statements.
end

class Foo
  prepend Bar, Baz
  ^^^^^^^^^^^^^^^^ Style/MixinGrouping: Put `prepend` mixins in separate statements.
end

module Foo
  extend Bar, Baz
  ^^^^^^^^^^^^^^^ Style/MixinGrouping: Put `extend` mixins in separate statements.
end
