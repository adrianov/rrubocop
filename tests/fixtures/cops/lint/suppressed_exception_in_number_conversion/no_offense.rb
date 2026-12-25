# frozen_string_literal: true

Integer(arg) rescue 0
Integer(arg) rescue record_error
Integer(arg, exception: false)
begin
  Integer(arg)
rescue CustomError
end
begin
  Integer(arg)
rescue ArgumentError, TypeError
end
begin
  Integer(arg)
rescue => e
  handle(e)
end
Integer(arg) if x
