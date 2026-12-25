def instance_method
^^^^^^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  super
end
def instance_method_with_args(arg)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  super(arg)
end
def self.class_method
^^^^^^^^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  super
end
class Foo
  def initialize
  ^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
    super
  end
  def other_class_method_with_parens
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
    super()
  end
end
private def method
        ^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  super
end
def initialize(arg)
^^^^^^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  # Comment.
  super
end
def method(k:)
^^^^^^^^^^^^^^ Lint/UselessMethodDefinition: Useless method definition detected.
  super
end
