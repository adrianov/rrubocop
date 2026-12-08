# rrubocop-filename: tests/fixtures/cops/rails/unique_validation_without_index/app/models/user.rb
class User < ApplicationRecord
  belongs_to :account

  validates :email, length: { minimum: 3 }
  validates :email, uniqueness: { scope: %i[name] }
  validates :account, uniqueness: true
  validates :email, uniqueness: true, if: :needs_email?
end

# Namespaced constant path → widgets_achievements_widgets (absent from schema) → no offense.
class Widgets::AchievementsWidget < ApplicationRecord
  validates :admin_title, uniqueness: true
end
