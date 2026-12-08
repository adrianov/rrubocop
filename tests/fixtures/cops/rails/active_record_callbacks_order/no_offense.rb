# rrubocop-filename: app/models/user.rb
class User < ApplicationRecord
  before_validation :normalize
  after_save :rename
  after_touch :sync
end

class Plain
  def after_save; end
end
