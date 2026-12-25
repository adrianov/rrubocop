result = list.map do |varOne, _x|
                      ^^^^^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.
  varOne + _x
end
items.each { |itEm| itEm }
              ^^^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.
bad = rows.group_by { |aN| aN }
                       ^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.
u ->(varOne) { varOne }
     ^^^^^^ Naming/BlockParameterName: Only use lowercase characters for block parameter.
