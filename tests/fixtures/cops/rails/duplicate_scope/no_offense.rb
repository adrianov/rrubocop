# rrubocop-filename: app/models/clean_product.rb
class CleanProduct < ApplicationRecord
  scope :visible, -> { where(visible: true) }
  scope :hidden, -> { where(visible: false) }
  scope :fresh, -> { where(fresh: true).order(:id) }

  def visible_scope
  end
end
