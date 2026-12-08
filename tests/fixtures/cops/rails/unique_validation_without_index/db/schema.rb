ActiveRecord::Schema.define(version: 1) do
  create_table "users", force: :cascade do |t|
    t.string "email"
    t.string "name"
    t.bigint "account_id"
    t.index ["email", "name"], name: "index_users_on_email_and_name", unique: true
    t.index ["account_id"], name: "index_users_on_account_id", unique: true
  end
end
