# rrubocop-filename: app/models/user.rb
class User < ApplicationRecord
  before_validation :normalize
  after_save :rename
  after_touch :sync
end

# Block-form callbacks are ignored by RuboCop (appear as `block` AST nodes).
class WithBlock < ApplicationRecord
  after_commit :push
  before_validation { email&.downcase! }
end

class Plain
  def after_save; end
end
