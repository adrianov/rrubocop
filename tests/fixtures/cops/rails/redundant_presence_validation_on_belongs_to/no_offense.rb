class Post < ApplicationRecord
  belongs_to :user
  validates :user, presence: true, if: -> { admin? }
  validates :user, presence: true, unless: :guest?
  validates :user, presence: true, strict: MissingUserError
  validates :user, presence: true, allow_nil: false
  validates :user
  validates :reviewer, presence: true
end

class Account < ApplicationRecord
  belongs_to :author, optional: true
  validates :author, presence: true
end

class Rating < ApplicationRecord
  belongs_to :creator, required: false
  validates :creator, presence: true
end

class Note < ApplicationRecord
  validates :user_id, presence: true
end
