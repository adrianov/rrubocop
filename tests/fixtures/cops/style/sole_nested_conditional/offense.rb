# frozen_string_literal: true

if condition_a
  if condition_b
  ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
    do_x
  end
end
unless condition_a
  unless condition_b
  ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `unless` conditions.
    do_x
  end
end
if condition_a
  do_x unless condition_b
       ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
end
if condition_a
  do_x if condition_b
       ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
end
do_x if condition_b if condition_a
     ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
if alpha
  if beta
  ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
    if gamma
    ^ Style/SoleNestedConditional: Consider merging nested conditions into outer `if` conditions.
      do_x
    end
  end
end
