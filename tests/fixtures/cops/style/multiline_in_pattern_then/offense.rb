case foo
in Integer
  putit("int")
in String then
          ^^^^ Style/MultilineInPatternThen: Do not use `then` for multiline `in` statement.
  putit("string")
in Array then
         ^^^^ Style/MultilineInPatternThen: Do not use `then` for multiline `in` statement.
end
