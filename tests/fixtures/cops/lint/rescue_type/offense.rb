begin
  bar
rescue nil
^^^^^^ Lint/RescueType: Rescuing from `nil` will raise a `TypeError` instead of catching the actual exception.
  baz
end
def foo
  bar
rescue 1, 'a', NameError
^^^^^^ Lint/RescueType: Rescuing from `1, 'a'` will raise a `TypeError` instead of catching the actual exception.
  baz
end
begin
  bar
rescue [], {}
^^^^^^ Lint/RescueType: Rescuing from `[], {}` will raise a `TypeError` instead of catching the actual exception.
  baz
end
