raise StandardError, 'msg'
raise MyError.new
raise Foo::Exception
module Gem
  def self.foo
    raise Exception
  end
end
def boom
  raise ::Foo::Exception
end
