eval('code', binding, __FILE__, __LINE__)
C.class_eval('code', __FILE__, __LINE__)
C.class_eval <<~RUBY, __FILE__, __LINE__ + 1
  code
RUBY
Kernel.eval('code', binding, __FILE__, __LINE__)
Foo.eval('code')
code = 'x'
eval(code)
