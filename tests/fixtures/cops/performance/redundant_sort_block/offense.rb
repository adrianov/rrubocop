array.sort { |a, b| a <=> b }
      ^^^^^^^^^^^^^^^^^^^^^^^ Performance/RedundantSortBlock: Use `sort` without block.

array.sort { _1 <=> _2 }
      ^^^^^^^^^^^^^^^^^^ Performance/RedundantSortBlock: Use `sort` without block.
