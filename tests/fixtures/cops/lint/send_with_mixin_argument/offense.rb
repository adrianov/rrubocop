# frozen_string_literal: true

Foo.send(:include, Bar)
    ^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `include Bar` instead of `send(:include, Bar)`.
Foo.send(:prepend, Bar, Baz)
    ^^^^^^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `prepend Bar, Baz` instead of `send(:prepend, Bar, Baz)`.
Foo.send("include", Bar)
    ^^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `include Bar` instead of `send("include", Bar)`.
Foo.public_send(:extend, Bar)
    ^^^^^^^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `extend Bar` instead of `public_send(:extend, Bar)`.
Foo.__send__(:include, Bar)
    ^^^^^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `include Bar` instead of `__send__(:include, Bar)`.
::Foo.send(:include, Bar)
      ^^^^^^^^^^^^^^^^^^^^ Lint/SendWithMixinArgument: Use `include Bar` instead of `send(:include, Bar)`.
