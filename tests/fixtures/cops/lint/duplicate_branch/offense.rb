if a
  do_x
else
^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  do_x
end
case x
when 1
  foo
when 2
^^^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  foo
end
begin
  r
rescue A
  h
rescue B
^^^^^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  h
end
case v
in A
  y
in B
^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  y
end
q ? m : m
        ^ Lint/DuplicateBranch: Duplicate branch body detected.
if a
  do_x
elsif b
^^^^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  do_x
end
if a
  do_x
elsif b
  do_y
else
^^^^ Lint/DuplicateBranch: Duplicate branch body detected.
  do_x
end
