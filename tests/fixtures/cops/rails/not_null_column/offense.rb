# rrubocop-filename: db/migrate/20200101000000_add_name.rb
add_column :users, :name, :string, null: false
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/NotNullColumn: Do not add a NOT NULL column without a default value.

add_reference :products, :category, null: false
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/NotNullColumn: Do not add a NOT NULL column without a default value.
