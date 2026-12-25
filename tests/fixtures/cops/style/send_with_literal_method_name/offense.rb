# frozen_string_literal: true

foo.public_send(:bar)
    ^ Style/SendWithLiteralMethodName: Use `bar` method call directly instead.
foo.public_send(:bar, 1)
    ^ Style/SendWithLiteralMethodName: Use `bar` method call directly instead.
user.public_send(:save)
     ^ Style/SendWithLiteralMethodName: Use `save` method call directly instead.
obj.public_send(:name?)
    ^ Style/SendWithLiteralMethodName: Use `name?` method call directly instead.
