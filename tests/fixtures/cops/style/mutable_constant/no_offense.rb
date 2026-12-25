# frozen_string_literal: true

CONST_B = 'str'
CONST_C = "int#{x}"
CONST_D = <<~EOS
  text
EOS
CONST_E = [1].freeze
CONST_F = 10
CONST_G = Other::THING
CONST_H = A.size
CONST_I = Struct.new
CONST_J = Struct.new(:a)
CONST_K = Struct.new do
  def f; 1; end
end
CONST_L = ENV['X']
CONST_M = ENV['X'] || 1
CONST_N = 1 + 2
CONST_O = A == B
CONST_P = :sym
CONST_Q = :"dyn#{x}"
CONST_R = nil
CONST_S = true
CONST_T = B::C
CONST ||= [1].freeze
