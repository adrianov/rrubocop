# rrubocop-filename: db/migrate/20240101000000_clean.rb
class CleanMigration < ActiveRecord::Migration[7.1]
  def change
    add_column :users, :name, :string
    add_column :users, :age, :integer, null: false
    add_column :users, :settings, :json, default: {}
    add_index :users, :email, unique: true
    create_table :widgets do |t|
      t.string :kind, index: true
    end
  end
end
