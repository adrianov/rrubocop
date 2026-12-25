obj.yield_self { |x| x.do_something }
    ^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
obj.yield_self(&:do_something)
    ^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
obj&.yield_self { |x| x }
     ^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
yield_self { |x| x }
^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
yield_self(&:foo)
^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
obj.yield_self do |x|
    ^^^^^^^^^^ Style/ObjectThen: Prefer `then` over `yield_self`.
  x
end
