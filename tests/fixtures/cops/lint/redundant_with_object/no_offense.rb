ary.each_with_object([]) { |v, o| v }
ary.each.with_object([]) { |v, o| v }
ary.each_with_object({}) { |(k, v), o| v }
ary.each { |v| v }
