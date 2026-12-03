def foo?
  return if condition
  ^^^^^^ Style/ReturnNilInPredicateMethodDefinition: Return `false` instead of `nil` in predicate methods.

  do_something?
end

def bar?
  return nil if condition
  ^^^^^^^^^^ Style/ReturnNilInPredicateMethodDefinition: Return `false` instead of `nil` in predicate methods.

  do_something?
end

def baz?
  if condition
    nil
    ^^^ Style/ReturnNilInPredicateMethodDefinition: Return `false` instead of `nil` in predicate methods.
  else
    true
  end
end
