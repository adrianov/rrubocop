# rrubocop-filename: app/models/clean_team.rb
class CleanTeam < ApplicationRecord
  belongs_to :owner
  has_one :contact
  has_many :players, class_name: 'User'
  has_many :coaches, class_name: 'Coach'
  belongs_to :captain, class_name: 'User'
  has_and_belongs_to_many :tags
end

class NotModel
  has_many :dup
  has_many :dup
end
