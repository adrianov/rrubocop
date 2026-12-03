# rrubocop-filename: db/migrate/20200101000000_change_users.rb
change_table :users do |t|
^^^^^^^^^^^^ Rails/BulkChangeTable: You can combine alter queries using `bulk: true` options.
  t.string :name
  t.string :nickname
end
