I18n.t :record_invalid, scope: [:activerecord, :errors, :messages]
                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Rails/DotSeparatedKeys: Use the dot-separated keys instead of specifying the `:scope` option.
I18n.t :title, scope: :invitation
                      ^^^^^^^^^^^ Rails/DotSeparatedKeys: Use the dot-separated keys instead of specifying the `:scope` option.
I18n.translate :x, scope: ['foo', 'bar']
                          ^^^^^^^^^^^^^ Rails/DotSeparatedKeys: Use the dot-separated keys instead of specifying the `:scope` option.
translate :y, scope: [:a, 'b.c']
                     ^^^^^^^^^^^ Rails/DotSeparatedKeys: Use the dot-separated keys instead of specifying the `:scope` option.
