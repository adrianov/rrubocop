class Foo
  def self::bar
          ^^^^ Style/ColonMethodDefinition: Do not use `::` for defining class methods.
    42
  end

  def self.baz
    1
  end
end
