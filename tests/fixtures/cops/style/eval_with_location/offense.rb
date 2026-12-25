eval('code')
^^^^^^^^^^^^ Style/EvalWithLocation: Pass a binding, `__FILE__`, and `__LINE__` to `eval`.
C.class_eval('code')
^^^^^^^^^^^^^^^^^^^^ Style/EvalWithLocation: Pass `__FILE__` and `__LINE__` to `class_eval`.
eval('code', binding, 'file.rb', __LINE__ + 2)
                      ^^^^^^^^^ Style/EvalWithLocation: Incorrect file for `eval`; use `__FILE__` instead of `'file.rb'`.
                                 ^^^^^^^^^ Style/EvalWithLocation: Incorrect line number for `eval`; use `__LINE__` instead of `__LINE__ + 2`.
C.class_eval('code', 'foo.rb', __LINE__)
                     ^^^^^^^^ Style/EvalWithLocation: Incorrect file for `class_eval`; use `__FILE__` instead of `'foo.rb'`.
C.class_eval('code', __FILE__)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/EvalWithLocation: Pass `__FILE__` and `__LINE__` to `class_eval`.
eval <<~RUBY, binding, __FILE__, __LINE__
  code
RUBY
# rrubocop-expect: 6:33 Style/EvalWithLocation: Incorrect line number for `eval`; use `__LINE__ + 1` instead of `__LINE__`.
eval('code', binding, __FILE__, __LINE__ + 1)
                                ^^^^^^^^^^^^ Style/EvalWithLocation: Incorrect line number for `eval`; use `__LINE__` instead of `__LINE__ + 1`.
C.class_eval('code', __FILE__, __LINE__ + 1)
                               ^^^^^^^^^^^^ Style/EvalWithLocation: Incorrect line number for `class_eval`; use `__LINE__` instead of `__LINE__ + 1`.
