# rrubocop-filename: app/models/user.rb
class User < ApplicationRecord
  attribute :confirmed_at, :datetime, default: Time.zone.now
                                               ^^^^^^^^^^^^^ Rails/AttributeDefaultBlockValue: Pass method in a block to `:default` option.
  attribute :roles, :string, array: true, default: []
                                                   ^^ Rails/AttributeDefaultBlockValue: Pass method in a block to `:default` option.
  attribute :configuration, default: {}
                                     ^^ Rails/AttributeDefaultBlockValue: Pass method in a block to `:default` option.
  attribute :legacy, default: ENV.fetch('KEY')
                              ^^^^^^^^^^^^^^^^ Rails/AttributeDefaultBlockValue: Pass method in a block to `:default` option.
end
