Set[:foo, :bar, :foo]
                ^^^^^ Lint/DuplicateSetElement: Remove the duplicate element in Set.
Set.new([1, 2, 1])
               ^ Lint/DuplicateSetElement: Remove the duplicate element in Set.
[:a, :b, :a].to_set
         ^^^ Lint/DuplicateSetElement: Remove the duplicate element in Set.
SortedSet[:x, :y, :x]
                  ^^^ Lint/DuplicateSetElement: Remove the duplicate element in SortedSet.
