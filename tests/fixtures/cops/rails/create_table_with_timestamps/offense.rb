# rrubocop-filename: db/migrate/20200101000000_create_users.rb
create_table :users
^^^^^^^^^^^^ Rails/CreateTableWithTimestamps: Add timestamps when creating a new table.

create_table :users do |t|
^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/CreateTableWithTimestamps: Add timestamps when creating a new table.
  t.string :name
end
