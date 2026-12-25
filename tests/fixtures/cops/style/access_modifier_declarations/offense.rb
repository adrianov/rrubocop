class Foo
  private def bar; end
  ^^^^^^^ Style/AccessModifierDeclarations: `private` should not be inlined in method definitions.
end
class Baz
  protected def baz; end
  protected def qux; end
  ^^^^^^^^^ Style/AccessModifierDeclarations: `protected` should not be inlined in method definitions.
end
