begin
  x
rescue MyException => e
  log(e)
end
begin
  y
rescue MyError => _e
  puts _e
end
begin
  z
rescue StandardError
  puts z
end
begin
  w
rescue => e
  puts e
end
def m
  x
rescue MyError => e
  puts e
end
foo { |exception| exception }
