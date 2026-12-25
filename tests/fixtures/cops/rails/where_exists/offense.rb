User.where(name: 'john').exists?
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereExists: Prefer `exists?(name: 'john')` over `where(name: 'john').exists?`.
User.where('age >= ?', 18).exists?
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereExists: Prefer `exists?(['age >= ?', 18])` over `where('age >= ?', 18).exists?`.
User.where(name: 'john', admin: true).exists?
     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/WhereExists: Prefer `exists?([name: 'john', admin: true])` over `where(name: 'john', admin: true).exists?`.
