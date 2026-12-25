class Post
  belongs_to :user
  validates :user, presence: true
                   ^^^^^^^^^^^^^^ Rails/RedundantPresenceValidationOnBelongsTo: Remove explicit presence validation for `user`.
  belongs_to :author, foreign_key: :user_id
  validates :user_id, presence: true
                      ^^^^^^^^^^^^^^ Rails/RedundantPresenceValidationOnBelongsTo: Remove explicit presence validation for `user_id`.
  belongs_to :user
  belongs_to :account
  validates :user, :account, presence: true
                             ^^^^^^^^^^^^^^ Rails/RedundantPresenceValidationOnBelongsTo: Remove explicit presence validation for `user`/`account`.
  belongs_to :user
  validates :user, presence: true, length: { minimum: 3 }
                   ^^^^^^^^^^^^^^ Rails/RedundantPresenceValidationOnBelongsTo: Remove explicit presence validation for `user`.
  belongs_to :user
  validates :user, :name, presence: true
                          ^^^^^^^^^^^^^^ Rails/RedundantPresenceValidationOnBelongsTo: Remove explicit presence validation for `user`.
end
