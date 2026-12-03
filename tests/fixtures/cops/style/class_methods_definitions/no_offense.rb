class A
  def self.three
  end
end

class A
  class << self
    private

    def three
    end
  end
end
