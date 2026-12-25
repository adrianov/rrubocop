Post.where(user_id: User.active.pluck(:id))
                                ^^^^^ Rails/PluckInWhere: Use `select` instead of `pluck` within `where` query method.
Post.where(user_id: User.active.ids)
                                ^^^ Rails/PluckInWhere: Use `select(:id)` instead of `ids` within `where` query method.
Project.where(owner_id: Team.main.pluck(:owner_id))
                                  ^^^^^ Rails/PluckInWhere: Use `select` instead of `pluck` within `where` query method.
Post&.where(user_id: User.active.pluck(:id))
                                 ^^^^^ Rails/PluckInWhere: Use `select` instead of `pluck` within `where` query method.
Comment.where(post_id: Post.limit(10).pluck(:id))
                                      ^^^^^ Rails/PluckInWhere: Use `select` instead of `pluck` within `where` query method.
