class Test
  def method_missing(name, *args)
  end
end
# rrubocop-expect: 2:6 Style/MissingRespondToMissing: When using `method_missing`, define `respond_to_missing?`.
class K
  def self.method_missing(*)
  end
end
# rrubocop-expect: 6:11 Style/MissingRespondToMissing: When using `method_missing`, define `respond_to_missing?`.