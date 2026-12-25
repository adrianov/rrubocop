# rrubocop-filename: db/migrate/20240101000000_safe.rb
class SafeColumns < ActiveRecord::Migration[7.1]
  def change
    add_column :users, :saved, :string
    add_column :users, :name, :string
    rename_column :users, :old_name, :new_name
    rename :users, :legacy, :renamed
    create_table :widgets do |t|
      t.string :kind
      t.integer :count
    end
    add_column :users, :method_name, :string
    add_column :users, :freezing, :string
    add_column :users, :new, :string
  end
end
