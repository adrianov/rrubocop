class SomeClass
  EXPIRES = 1.week

  def self.expired_at
    EXPIRES.since
  end

  def self.other
    1.week.since
  end
end
