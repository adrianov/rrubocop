class C
  def initialize
    @x = 1
  end
  def setup
    @y ||= 2
  end
  def initialize
    @a = 1
    @b ||= 2
  end
  def initialize
  end
  def self.initialize
    @s ||= 1
  end
  def initialize
    @n ||= 1 unless flag
  end
  def initialize(a)
    @a = a
  end
end
