# frozen_string_literal: true

if 99 == foo
   ^ Style/YodaCondition: Reverse the order of the operands `99 == foo`.
end
if 'bar' != foo
   ^ Style/YodaCondition: Reverse the order of the operands `'bar' != foo`.
end
puts 42 >= bar
     ^ Style/YodaCondition: Reverse the order of the operands `42 >= bar`.
foo if 10 < bar
       ^ Style/YodaCondition: Reverse the order of the operands `10 < bar`.
x = nil == value
    ^ Style/YodaCondition: Reverse the order of the operands `nil == value`.
y = [1, 2] == list
    ^ Style/YodaCondition: Reverse the order of the operands `[1, 2] == list`.
z = CONST::X == obj
    ^ Style/YodaCondition: Reverse the order of the operands `CONST::X == obj`.
