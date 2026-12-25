class Foo
  attr_reader :bar, :bax
  attr_accessor :baz

  def method; end

  private

  attr_reader :priv
end
class Comments
  # may be intended comment for bar.
  attr_reader :bar
  attr_reader :baz
end
class Sigged
  sig { returns(String) }
  attr_reader :bax
  attr_reader :baz
end
