class Comment
  belongs_to :post, foreign_key: 'post_id'
                    ^^^^^^^^^^^^^^^^^^^^^^ Rails/RedundantForeignKey: Specifying the default value for `foreign_key` is redundant.
end

class Post
  has_many :comments, foreign_key: 'post_id'
                      ^^^^^^^^^^^^^^^^^^^^^^ Rails/RedundantForeignKey: Specifying the default value for `foreign_key` is redundant.
end
