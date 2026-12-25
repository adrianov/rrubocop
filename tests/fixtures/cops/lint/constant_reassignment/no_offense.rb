X = 1
class A
  Y = 1
end
module M
  Z = 2
end
B::C = 3
::D = 4
E = 5 if flag
E = 6 unless flag
K = 7
remove_const :K
class P
  W = 8
  W ||= 9
  remove_const :W
  W = 10
end
X ||= 11
self::T = 12
R = (13)
class Inner1
  class Inner2
    V = 1
  end
  V = 2
end
Foo::NIL
