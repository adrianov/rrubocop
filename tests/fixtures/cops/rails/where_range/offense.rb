User.where('age >= ?', 18)
     ^^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `where(age: 18..)` instead of manually constructing SQL.
User.where('age < ?', 18)
     ^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `where(age: ...18)` instead of manually constructing SQL.
User.where('age >= ? AND age <= ?', 18, 65)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `where(age: 18..65)` instead of manually constructing SQL.
User.where('age >= :low', low: 18)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `where(age: 18..)` instead of manually constructing SQL.
User.where('age >= :low AND age <= :high', low: 18, high: 65)
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `where(age: 18..65)` instead of manually constructing SQL.
User.where.not('age >= ?', 18)
     ^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereRange: Use `not(age: 18..)` instead of manually constructing SQL.
