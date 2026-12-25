class Point
  def single_hash
    [a].hash
    ^^^^^^^^ Security/CompoundHash: Delegate hash directly without wrapping in an array when only using a single value.
  end

  def redundant
    [a.hash, b].hash
     ^^^^^^ Security/CompoundHash: Calling .hash on elements of a hashed array is redundant.
  end

  def hash
    @a ^ @b
    ^^^^^^^ Security/CompoundHash: Use `[...].hash` instead of combining hash values manually.
  end
end
