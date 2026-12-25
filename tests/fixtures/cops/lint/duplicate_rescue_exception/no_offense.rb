begin
  x
rescue A
  y
rescue B
  z
rescue
  w
end
begin
  x
rescue A, B, C
  y
end
x rescue y
