!x
!something.nil?
def foo?
  !!return_value
end
def foo
  if condition
    !!value
  end
end
define_method :foo? do
  !!return_value
end
