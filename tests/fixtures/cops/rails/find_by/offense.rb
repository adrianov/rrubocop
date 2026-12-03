User.where(id: x).take
     ^^^^^^^^^^^^^^^^^ Rails/FindBy: Use `find_by` instead of `where.take`.

User.where(id: x)&.take
     ^^^^^^^^^^^^^^^^^^ Rails/FindBy: Use `find_by` instead of `where&.take`.
