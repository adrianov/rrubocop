class A
  attr_accessor :foo,
                    ^ Lint/TrailingCommaInAttributeDeclaration: Avoid leaving a trailing comma in attribute declarations.

  def bar
    1
  end
end
class B
  attr_reader :x, :y,
                    ^ Lint/TrailingCommaInAttributeDeclaration: Avoid leaving a trailing comma in attribute declarations.

  def baz
    2
  end
end
