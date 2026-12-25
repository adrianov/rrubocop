class C
  def foo
    @foo ||= calculate_expensive_thing
  end
  def memo
    @memo ||= begin
      calculate_expensive_thing
    end
  end
  def foo_with_helper
    helper_variable = something_we_need_to_calculate_foo
    @foo_with_helper ||= calculate_expensive_thing(helper_variable)
  end
  def bar
    return @bar if defined?(@bar)
    @bar = 1
  end
  def _bar
    @bar ||= 2
  end
  define_method(:qux) do
    @qux ||= calculate_expensive_thing
  end
  define_method(:wam) do
    return @wam if defined?(@wam)
    @wam = 1
  end
  def initialize
    @whatever ||= 5
  end
  def initialize_dup(other)
    @other ||= 6
  end
  def pred?
    @pred ||= 1
  end
  def assign!
    @assign = 1
  end
  def setter=(value)
    @setter ||= value
  end
  def nested_block
    items.each { @other ||= 1 }
    @nested_block ||= 2
  end
end
