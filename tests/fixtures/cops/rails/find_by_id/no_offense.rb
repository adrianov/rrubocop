User.find(id)
User.where(id: id).take
User.find_by!(name: name)
User.find_by_id(id)
User.find_by(id: id)
User.where(id: id, name: name).take!
User.where(name: name).take!
User.find_by!(id: id, name: name)
User.where(user_id: id).take!
Post.where(id: id).first!
