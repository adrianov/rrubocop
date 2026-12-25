it = 5
def m
  it = 5
  it
end
foo { |it| it }
foo { var = 5 }
foo { it }
foo { it.thing = 5 }
