if /foo/
   ^^^^ Lint/RegexpAsCondition: Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.
  do_something
end
if /foo/ =~ $_
  do_something
end
while /bar/
      ^^^^ Lint/RegexpAsCondition: Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.
  1
end
val = 1 if /baz/
           ^^^^ Lint/RegexpAsCondition: Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.
do_something unless /qux/
                    ^^^^ Lint/RegexpAsCondition: Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.
x = if /foo/ then 1 end
       ^^^^ Lint/RegexpAsCondition: Do not use regexp literal as a condition. The regexp literal matches `$_` implicitly.
