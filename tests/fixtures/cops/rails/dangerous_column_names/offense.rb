# rrubocop-filename: db/migrate/20240101000000_dangerous.rb
class DangerousProbe < ActiveRecord::Migration[7.1]
  def change
    add_column :users, :save, :string
                       ^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
    add_column :users, "hash", :string
                       ^^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
    rename_column :users, :old, :hash
                                ^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
    rename :users, :save, :saved
                   ^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
    create_table :widgets do |t|
      t.string :class
               ^^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
      t.integer :save
                ^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
    end
    add_column :users, :freeze, :string
                       ^^^^^^^ Rails/DangerousColumnNames: Avoid dangerous column names.
  end
end
