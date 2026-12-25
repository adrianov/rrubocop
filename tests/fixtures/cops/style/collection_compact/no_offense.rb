array.reject { |e| e.bad? }
array.select { |e| !e.bad? }
array.reject { |e, i| e.nil? }
array.grep_v(/x/)
array.grep_v(String)
array.compact
hash.compact!
params.reject(&:nil?)
array.select(&:foo?)
array.reject(&:foo?)
