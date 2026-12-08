has_many :comments, dependent: :destroy
has_one :profile, dependent: :nullify
has_many :comments, through: :posts

class Snapshot < ApplicationRecord
  def readonly?
    true
  end

  has_many :rows
end
