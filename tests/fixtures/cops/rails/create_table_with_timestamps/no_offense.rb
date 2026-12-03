# rrubocop-filename: db/migrate/20200101000000_create_users.rb
create_table :users do |t|
  t.string :name
  t.timestamps
end

create_table :users, id: false do |t|
  t.integer :user_id
end

create_table :users, &:timestamps
