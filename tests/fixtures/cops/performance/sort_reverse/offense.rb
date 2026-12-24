array.sort { |a, b| b <=> a }
      ^^^^^^^^^^^^^^^^^^^^^^^ Performance/SortReverse: Use `sort.reverse` instead.

array.sort { _2 <=> _1 }
      ^^^^^^^^^^^^^^^^^^ Performance/SortReverse: Use `sort.reverse` instead.
