include Bar
^^^^^^^^^^^ Style/MixinUsage: `include` is used at the top level. Use inside `class` or `module`.

extend Foo::Bar
^^^^^^^^^^^^^^^ Style/MixinUsage: `extend` is used at the top level. Use inside `class` or `module`.

prepend Foo
^^^^^^^^^^^ Style/MixinUsage: `prepend` is used at the top level. Use inside `class` or `module`.

if RUBY_VERSION >= '3.0'
  include Foo
  ^^^^^^^^^^^ Style/MixinUsage: `include` is used at the top level. Use inside `class` or `module`.
end

def some_method
  include Foo
  ^^^^^^^^^^^ Style/MixinUsage: `include` is used at the top level. Use inside `class` or `module`.
end
