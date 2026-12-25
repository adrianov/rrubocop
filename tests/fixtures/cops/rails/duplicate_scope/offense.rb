# rrubocop-filename: app/models/product.rb
class Product < ApplicationRecord
  scope :visible, -> { where(visible: true) }
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DuplicateScope: Multiple scopes share this same where clause.
  scope :hidden, -> { where(visible: true) }
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DuplicateScope: Multiple scopes share this same where clause.
  scope :fresh, -> { where(fresh: true) }
end
