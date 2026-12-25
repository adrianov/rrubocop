require 'foo'
require 'bar'
require_relative 'foo'
Kernel.require 'baz'
def a
  require 'foo'
end
def b
  require 'foo'
end
