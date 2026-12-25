# rrubocop-filename: app/models/clean_callbacks.rb
class CleanCallbacks < ApplicationRecord
  after_create_commit :log_create
  after_update_commit :log_update
  after_destroy_commit :log_destroy
  after_commit :audit, on: :create
  after_commit :finalize, if: :ready?
  before_save :prepare
end

class StringCallbacks < ApplicationRecord
  after_create_commit "log_action"
  after_update_commit "log_action"
  after_create_commit log_action
end
