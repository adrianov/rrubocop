User.where.not(name: 'Gabe')
User.where('name = ?', 'Gabe')
User.where('age >= ?', 18)
User.where('name = :name', name: 'Gabe')
