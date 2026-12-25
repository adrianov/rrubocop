array.each { use_array_element_as_numbered_parameter(_1) }
hash.each { use_only_hash_value_as_numbered_parameter(_2) }
m { _1 + _1 }
m { puts _1 }
x { |a, b| a + b }
m { _10 }
