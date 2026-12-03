# rrubocop-filename: db/migrate/20200101000000_good.rb
def change
  remove_column :users, :name, :string
  drop_table :users do |t|
    t.string :name
  end
  reversible do |dir|
    dir.up { execute "SELECT 1" }
  end
end

def up
  change_column :users, :name, :string
end
