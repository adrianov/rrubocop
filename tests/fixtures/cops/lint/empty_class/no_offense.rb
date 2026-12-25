class Foo
  def m; end
end
class Foo < Bar
end
class Bar
  class << self
    attr_reader :x
  end
end
class << obj
  attr_reader :x
end
module M
end
