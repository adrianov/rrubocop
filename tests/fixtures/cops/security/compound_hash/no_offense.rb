class Point
  attr_reader :a, :b

  def initialize(a, b)
    @a = a
    @b = b
  end

  def hash
    [a, b].hash
  end

  # combining outside a hash method: no offense
  def combined_xor
    a ^ b ^ c
  end

  def size_plus_one
    a + 1
  end

  def to_h
    { a: a, b: b }
  end

  def non_hash_define
    define_method(:to_s) do
      @a * @b
    end
  end

  def hash_with_params(x)
    x ^ @a
  end
end
