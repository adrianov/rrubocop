case foo
when bar then do_something
when baz
  do_something_else
when bar, baz then do_other
end

case foo
when bar
when baz
  do_something
end

case foo
when bar,
     baz then
  do_something
end
