User.where('name = ?', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `where(name: 'Gabe')` instead of manually constructing SQL.
User.where('users.name = ?', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `where(users: { name: 'Gabe' })` instead of manually constructing SQL.
User.where.not('name = :name', name: 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `not(name: 'Gabe')` instead of manually constructing SQL.
User.where.not('name = ?', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `not(name: 'Gabe')` instead of manually constructing SQL.
User.where('name IN (?)', 'Gabe')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `where(name: 'Gabe')` instead of manually constructing SQL.
User.where('name IS NULL')
     ^^^^^^^^^^^^^^^^^^^^ Rails/WhereEquals: Use `where(name: nil)` instead of manually constructing SQL.
