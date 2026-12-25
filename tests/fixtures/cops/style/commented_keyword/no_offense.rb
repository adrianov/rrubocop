class Foo
  do_something
end
# a plain comment above
def m
  1
end
begin
  x
end
class X # :nodoc:
end
def y; end # :yields:
def z; end #: RBS annotation
def w; end # steep:ignore
def v; end # rubocop:disable Style/CommentedKeyword
end # rubocop:todo Style/CommentedKeyword
