ary.map { |e| e }
ary.filter_map { |e| e }
ary.select { |e| c? }
ary.map { |e| c? ? e : d }.compact
ary.map { |e| c? ? e : nil }.compact
ary.map { |e| v if c? }.compact
ary.map { |e| e if c? }
ary.map { |e| e if c? }.compact!
