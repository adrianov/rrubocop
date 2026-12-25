User.exists?(name: 'john')
User.exists?(1)
User.where(name: 'john').any?
User.exists?('name = ?', 'Gabe')
