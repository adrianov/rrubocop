UNSAFE_STRING_METHODS.each do |unsafe_method|
  class_eval("def #{unsafe_method}(*params, &block); end")
  ^^^^^^^^^^ Style/DocumentDynamicEvalDefinition: Add a comment block showing its appearance if interpolated.
end
class_eval <<~EOT
^^^^^^^^^^ Style/DocumentDynamicEvalDefinition: Add a comment block showing its appearance if interpolated.
  def #{unsafe_method}(*params, &block)
    to_str.#{unsafe_method}(*params, &block)
  end
EOT
