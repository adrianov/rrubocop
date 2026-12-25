foo.none?
foo.any? { |f| f.even? }
foo.select { |f| f.even? }
foo.reject { |f| f == 7 }
!!foo.none?
!(foo.class < Numeric)
!(foo < Integer)
!foo&.none?
foo.select do |f|
  next if f.zero?
  f != 1
end
