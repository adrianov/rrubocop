Post.where(user_id: active_users.pluck(:id))
Post.where(user_id: User.active.select(:id))
Post.where(user_id: User.active.map(&:id))
User.pluck(:id)
active_ids = User.active.pluck(:id)
Post.where(user_id: active_ids)

# `where.not` is not matched: the reference walks the ancestor chain only.
Post.where.not(user_id: User.active.pluck(:id))
