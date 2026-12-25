# rrubocop-filename: db/migrate/20240101000000_add_index_probe.rb
class AddIndexProbe < ActiveRecord::Migration[7.1]
  def change
    add_column :users, :column, :integer, index: true
                                          ^^^^^^^^^^^ Rails/AddColumnIndex: `add_column` does not accept an `index` key, use `add_index` instead.
    add_column :users, :email, :string, index: { unique: true }, null: false
                                        ^^^^^^^^^^^^^^^^^^^^^^^ Rails/AddColumnIndex: `add_column` does not accept an `index` key, use `add_index` instead.
    add_column :posts, "counter", :integer, "index" => true
                                            ^^^^^^^^^^^^^^^ Rails/AddColumnIndex: `add_column` does not accept an `index` key, use `add_index` instead.
    add_column :things, :solo, :integer, index: true
                                         ^^^^^^^^^^^ Rails/AddColumnIndex: `add_column` does not accept an `index` key, use `add_index` instead.
  end
end
