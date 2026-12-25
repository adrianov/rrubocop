class_eval("def foo; end")
class_eval("def #{unsafe_method}; end # def foo; end")
class_eval <<~EOT
  def #{unsafe_method}(*params, &block)       # def capitalize(*params, &block)
    to_str.#{unsafe_method}(*params, &block)  #   to_str.capitalize(*params, &block)
  end                                         # end
EOT
class_eval <<~EOT
#def capitalize(*params, &block)
#end

def #{unsafe_method}(*params, &block)
end
EOT
obj.evalx("def #{m}; end")
x = 1
