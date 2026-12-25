# rrubocop-filename: app/models/team.rb
class Team < ApplicationRecord
  belongs_to :owner
  ^^^^^^^^^^^^^^^^^ Rails/DuplicateAssociation: Association `owner` is defined multiple times. Don't repeat associations.
  has_one :contact
  has_one :owner
  ^^^^^^^^^^^^^^ Rails/DuplicateAssociation: Association `owner` is defined multiple times. Don't repeat associations.
  belongs_to :owner
  ^^^^^^^^^^^^^^^^^ Rails/DuplicateAssociation: Association `owner` is defined multiple times. Don't repeat associations.
  has_many :players, class_name: 'User'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DuplicateAssociation: Association `class_name: 'User'` is defined multiple times. Don't repeat associations.
  has_many :admins, class_name: 'User'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DuplicateAssociation: Association `class_name: 'User'` is defined multiple times. Don't repeat associations.
  belongs_to :captain, class_name: 'User'
end
