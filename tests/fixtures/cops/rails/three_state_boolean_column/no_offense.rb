add_column :users, :active, :boolean, default: true, null: false
t.column :active, :boolean, default: false, null: false
t.boolean :active, default: true, null: false
add_column :users, :active, :string
class FixNulls < ActiveRecord::Migration[7.0]
  def change
    change_column_null :users, :active, false
    add_column :users, :admin, :boolean
  end
end
