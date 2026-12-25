User.where('name != ?', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNot: Use `where.not(name: 'Gabe')` instead of manually constructing negated SQL in `where`.
User.where('name <> :name', name: 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNot: Use `where.not(name: 'Gabe')` instead of manually constructing negated SQL in `where`.
User.where('name NOT IN (?)', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNot: Use `where.not(name: 'Gabe')` instead of manually constructing negated SQL in `where`.
User.where('users.name IS NOT NULL')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNot: Use `where.not(users: { name: nil })` instead of manually constructing negated SQL in `where`.
