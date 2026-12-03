# rrubocop-filename: tests/fixtures/cops/rails/unique_validation_without_index/app/models/user.rb
class User < ApplicationRecord
  validates :email, length: { minimum: 3 }
end
