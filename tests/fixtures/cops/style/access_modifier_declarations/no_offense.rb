class Foo
  private

  def bar; end

  private :bar
  protected *NAMES
  public attr_reader :baz
  private alias_method :qux, :foo
  private def late; end if ready
end
