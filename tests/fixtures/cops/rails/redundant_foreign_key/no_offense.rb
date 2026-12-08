class Comment
  belongs_to :author, foreign_key: 'user_id'
  belongs_to :post
end

class Post
  has_many :comments
  # Scope lambda: RuboCop does not flag foreign_key here.
  has_many :light_comments, -> { select(:id) }, class_name: 'Comment', foreign_key: :post_id
end
