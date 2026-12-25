bar = [foo.min, foo.max]
      ^^^^^^^^^^^^^^^^^^ Style/MinMax: Use `foo.minmax` instead of `[foo.min, foo.max]`.

[a.min, a.max]
^^^^^^^^^^^^^^ Style/MinMax: Use `a.minmax` instead of `[a.min, a.max]`.

def m
  return foo.min, foo.max
         ^^^^^^^^^^^^^^^^ Style/MinMax: Use `foo.minmax` instead of `foo.min, foo.max`.
end

return list.min, list.max
       ^^^^^^^^^^^^^^^^^^ Style/MinMax: Use `list.minmax` instead of `list.min, list.max`.
