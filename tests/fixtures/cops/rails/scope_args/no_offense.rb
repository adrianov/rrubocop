scope :active, "adsf"
scope :active, -> { where(active: true) }
scope :active, ->(active) { where(active: active) }
scope :active, lambda { where(active: true) }
scope :active, proc { where(active: true) }
