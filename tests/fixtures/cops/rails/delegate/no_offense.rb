delegate :bar, to: :foo
delegate :bar, to: :foo, prefix: true

def bar
  foo&.bar
end

private
def bar
  foo.bar
end
