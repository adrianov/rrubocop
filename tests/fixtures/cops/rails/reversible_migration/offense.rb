# rrubocop-filename: db/migrate/20200101000000_bad.rb
def change
  change_column :users, :name, :string
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ReversibleMigration: change_column is not reversible.

  execute "ALTER TABLE users ..."
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ReversibleMigration: execute is not reversible.

  drop_table :users
  ^^^^^^^^^^^^^^^^^ Rails/ReversibleMigration: drop_table(without block) is not reversible.

  remove_column :users, :name
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/ReversibleMigration: remove_column(without type) is not reversible.
end
