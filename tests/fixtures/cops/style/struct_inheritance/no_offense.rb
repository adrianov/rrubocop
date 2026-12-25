# frozen_string_literal: true

Employee = Struct.new(:name)
Employee = Struct.new(:name) do
  def greet; end
end
class Manager; end
class Kid < Employee; end
class Parent < Foo::Struct.new(:name); end
