# rrubocop-filename: app/models/audit_log.rb
class AuditLog < ApplicationRecord
  after_commit :log_action, on: :create
  after_create_commit :log_action
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/AfterCommitOverride: There can only be one `after_*_commit :log_action` hook defined for a model.
  after_update_commit :log_action
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/AfterCommitOverride: There can only be one `after_*_commit :log_action` hook defined for a model.
  after_commit :log_action, on: :destroy
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/AfterCommitOverride: There can only be one `after_*_commit :log_action` hook defined for a model.
  after_destroy_commit :log_destroy
  after_save_commit :track
end

class Weird
  after_save_commit :track
  after_save_commit :track
  ^^^^^^^^^^^^^^^^^^^^^^^^ Rails/AfterCommitOverride: There can only be one `after_*_commit :track` hook defined for a model.
end
