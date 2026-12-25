list.sort_by { |x| x.rank }.first
     ^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantSort: Use `min_by` instead of `sort_by...first`.

list.sort_by { |x| x.rank }.last
     ^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantSort: Use `max_by` instead of `sort_by...last`.

list.sort.first
     ^^^^^^^^^^ Style/RedundantSort: Use `min` instead of `sort...first`.

list.sort.last
     ^^^^^^^^^ Style/RedundantSort: Use `max` instead of `sort...last`.

list.sort.at(0)
     ^^^^^^^^^^ Style/RedundantSort: Use `min` instead of `sort...at(0)`.

list.sort[-1]
     ^^^^^^^^ Style/RedundantSort: Use `max` instead of `sort...[-1]`.
