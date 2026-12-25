begin
  bar
rescue
  baz
end
def foo
  bar
rescue NameError
  baz
end
