# frozen_string_literal: true

def sh3(a)
  a ||= 42
  puts a
end
def sh5(a)
  if x
    a = 1
  end
  puts a
end
def sh6(a)
  b = a
  a = 42
  puts b
end
def s13(a)
  super
  a = 42
  puts a
end
def s14(a)
  a = a + 1
  a = 42
  puts a
end
def s15(a)
  b = block_that { a }
  a = 42
  puts b
end
foo do |a; b|
  b = 2
  puts a
end
