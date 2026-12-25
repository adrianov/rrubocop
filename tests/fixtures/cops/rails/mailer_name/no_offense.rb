class UserMailer < ActionMailer::Base
end

class UserMailer < ApplicationMailer
end

class Admin::UserMailer < ApplicationMailer
end

UserMailer = Class.new(ActionMailer::Base)
Admin::UserMailer = Class.new(ActionMailer::Base)
OtherThing = Class.new(StandardError)
CustomThing = Class.new
class Thing < ApplicationRecord
end
class Widget
end
