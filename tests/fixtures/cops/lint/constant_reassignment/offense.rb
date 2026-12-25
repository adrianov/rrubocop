X = :foo
X = :bar
^^^^^^^^ Lint/ConstantReassignment: Constant `X` is already assigned in this namespace.
class A
  X = 1
  X = 2
  ^^^^^ Lint/ConstantReassignment: Constant `X` is already assigned in this namespace.
end
module M
  Y = 1
  Y = 2
  ^^^^^ Lint/ConstantReassignment: Constant `Y` is already assigned in this namespace.
end
B::C = 1
B::C = 2
^^^^^^^^ Lint/ConstantReassignment: Constant `C` is already assigned in this namespace.
::D = 1
::D = 2
^^^^^^ Lint/ConstantReassignment: Constant `D` is already assigned in this namespace.
E = 1 if flag
E = 2
G = 3
remove_const :G
G = 4
^^^^^ Lint/ConstantReassignment: Constant `G` is already assigned in this namespace.
class N
  Z = 'a'
  remove_const 'Z'
  Z = 'b'
end
class Q
  S = 1
end
Q::S = 2
^^^^^^^^ Lint/ConstantReassignment: Constant `S` is already assigned in this namespace.
