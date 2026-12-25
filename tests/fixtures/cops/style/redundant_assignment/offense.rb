def calculate
  total = 5
  ^^^^^ Style/RedundantAssignment: Redundant assignment before returning detected.
  total
end

def pick
  value = fetch_value
  ^^^^^^^^^^^^^^^^^^^ Style/RedundantAssignment: Redundant assignment before returning detected.
  value
end

def both
  a = 1
  b = 2
  a
  b
end

def reassigns_param(param)
  param = param + 1
  ^^^^^^^^^^^^^^^^^ Style/RedundantAssignment: Redundant assignment before returning detected.
  param
end
