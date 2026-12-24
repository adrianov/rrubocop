send('do_something')
     ^^^^^^^^^^^^^^ Performance/StringIdentifierArgument: Use `:do_something` instead of `'do_something'`.

attr_accessor 'do_something'
              ^^^^^^^^^^^^^^ Performance/StringIdentifierArgument: Use `:do_something` instead of `'do_something'`.

instance_variable_get('@ivar')
                      ^^^^^^^ Performance/StringIdentifierArgument: Use `:@ivar` instead of `'@ivar'`.
