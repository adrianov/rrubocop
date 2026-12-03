# rrubocop-filename: tests/fixtures/cops/rails/unique_validation_without_index/app/models/user.rb
class User < ApplicationRecord
  validates :email, uniqueness: true
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/UniqueValidationWithoutIndex: Uniqueness validation should have a unique index on the database column.
end
