# rrubocop-filename: db/migrate/20200101000000_add_name.rb
add_column :users, :name, :string, null: true
add_column :users, :name, :string, null: false, default: ''
add_reference :products, :category
