User.where.not(trashed: true, role: 'admin')
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNotWithMultipleConditions: Use a SQL statement instead of `where.not` with multiple conditions.
User.where.not(posts: { trashed: true, title: 'Rails' })
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereNotWithMultipleConditions: Use a SQL statement instead of `where.not` with multiple conditions.
