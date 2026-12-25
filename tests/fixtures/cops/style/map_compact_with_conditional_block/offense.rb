ary.map { |e| c? ? e : next }.compact
    ^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `select`.

ary.map { |e| c? ? next : e }.compact
    ^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `reject`.

ary.filter_map { |e| c? ? e : next }
    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `filter_map { ... }` with `select`.

ary.map do |e|
    ^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `select`.
  if c?
    e
  else
    next
  end
end.compact

ary.map do |e|
    ^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `reject`.
  next if c?
  e
end.compact

ary.map { |e| e if c? }.compact
    ^^^^^^^^^^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `select`.

ary.map { |e| e unless c? }.compact
    ^^^^^^^^^^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `reject`.

ary.map do |e|
    ^^^^^^^^^^ Style/MapCompactWithConditionalBlock: Replace `map { ... }.compact` with `select`.
  next e if c?
  nil
end.compact
