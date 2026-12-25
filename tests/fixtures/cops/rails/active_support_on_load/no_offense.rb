ActiveSupport.on_load(:active_record) { include MyClass }
include MyHelper
ActiveRecord::Base.include
foo.include(Bar)
ActiveRecord::Base.send(:include, MyMod)
class Foo < ApplicationRecord
  include Trackable
end
