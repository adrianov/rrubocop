class Comment
  belongs_to :author, foreign_key: 'user_id'
  belongs_to :post
end

class Post
  has_many :comments
end
