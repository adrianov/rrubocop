# frozen_string_literal: true

foo.bar
foo.public_send(bar_var)
foo.public_send(:class)
foo.public_send(:retry)
foo.public_send("bar_#{x}")
foo.public_send(:[]=)
foo.public_send(:+, 1)
foo.send(:bar)
foo.__send__(:bar)
foo.public_send(bar)
