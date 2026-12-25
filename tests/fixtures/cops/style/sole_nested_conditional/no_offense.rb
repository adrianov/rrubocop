# frozen_string_literal: true

if condition_a
  do_x
else
  do_y if condition_b
end
if condition_a
  do_x
elsif condition_b
  do_y
end
condition_a ? do_x : do_y
do_x if condition_a || do_y_if(condition_b)
if (value = compute)
  do_x if value
end
if condition_a
  prepare
  do_x if condition_b
end
unless list.empty?
  do_x
end
return unless condition_a
