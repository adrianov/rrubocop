case foo
in Integer then putit("int")
in String
  putit("string")
in Integer | Float
  putit("number")
in [Integer, String] then putit(1)
end
