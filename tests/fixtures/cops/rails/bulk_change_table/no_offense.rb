# rrubocop-filename: db/migrate/20200101000000_change_users.rb
change_table :users, bulk: true do |t|
  t.string :name
  t.string :nickname
end

change_table :users do |t|
  t.string :name
end
