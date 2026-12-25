case foo
when bar then do_something
when baz then
         ^^^^ Style/MultilineWhenThen: Do not use `then` for multiline `when` statement.
  do_something_else
when bar, baz then
              ^^^^ Style/MultilineWhenThen: Do not use `then` for multiline `when` statement.
  do_other
end
