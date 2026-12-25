begin
  x
rescue MyException => exception
                      ^^^^^^^^^ Naming/RescuedExceptionsVariableName: Use `e` instead of `exception`.
  log(exception)
end
begin
  y
rescue MyError => _err
                  ^^^^ Naming/RescuedExceptionsVariableName: Use `_e` instead of `_err`.
  puts _err
end
begin
  z
rescue A => e2
            ^^ Naming/RescuedExceptionsVariableName: Use `e` instead of `e2`.
  puts e2
rescue B => err9
            ^^^^ Naming/RescuedExceptionsVariableName: Use `e` instead of `err9`.
  puts err9
end
