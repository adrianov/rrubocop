CONST = [1, 2, 3]
        ^^^^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_A = {a: 1}
          ^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_B = 'str'
          ^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_C = "int#{x}"
          ^^^^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_D = 1..2
          ^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_E = (1..2)
          ^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_F = /re/
          ^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_G = <<~EOS
          ^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
  text
EOS
CONST_H = *x
          ^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_I = %w[a b]
          ^^^^^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST ||= [1]
          ^^^ Style/MutableConstant: Freeze mutable objects assigned to constants.
CONST_J = 'a' + 'b'
