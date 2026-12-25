case value
when :a
  do_something
when :b
^^^^^^^ Lint/EmptyWhen: Avoid `when` branches without a body.
end
case x
when 1, 2
  a
when 3
^^^^^^ Lint/EmptyWhen: Avoid `when` branches without a body.
end
