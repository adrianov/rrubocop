def foo?
  return false if condition

  do_something?
end

def bar?
  if condition
    false
  else
    true
  end
end

def not_predicate
  return if condition
end
