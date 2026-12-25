# frozen_string_literal: true

class Employee < Struct.new(:name)
                 ^ Style/StructInheritance: Don't extend an instance initialized by `Struct.new`. Use a block to customize the struct.
end

class Manager < ::Struct.new(:title)
                ^ Style/StructInheritance: Don't extend an instance initialized by `Struct.new`. Use a block to customize the struct.
end

class Person < Struct.new(:name, :age)
               ^ Style/StructInheritance: Don't extend an instance initialized by `Struct.new`. Use a block to customize the struct.
  def greet
  end
end

class Worker < Struct.new(:name) do
               ^ Style/StructInheritance: Don't extend an instance initialized by `Struct.new`. Use a block to customize the struct.
    def anonym; end
  end
end
