# frozen_string_literal: true

foo, bar = method_call
foo, _bar = method_call
_, foo = method_call
foo, *rest, _ = method_call
plain = method_call
