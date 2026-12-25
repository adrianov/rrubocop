# rrubocop-filename: app/models/clean_user.rb
class CleanUser < ApplicationRecord
  attribute :role, :string, default: :customer
  attribute :activated, :boolean, default: false
  attribute :login_count, :integer, default: 0
  attribute :name, :string, default: 'nobody'
  attribute :ratio, :float, default: 0.5
  attribute :custom_attribute, :integer, default: FOO
  attribute :settings, :json, default: -> { {} }
  attribute :tags, :string, array: true, default: -> { [] }
  attribute :plain, :string
end
