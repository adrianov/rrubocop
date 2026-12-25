if x
^^^^^^^^^^^^^^^^^^^ Style/RedundantCondition: Use double pipes `||` instead.
  x
else
  'foo'
end

x.nil? ? true : x
       ^^^^^^^^ Style/RedundantCondition: Use double pipes `||` instead.

x.nil? ? true : false
       ^^^^^^^^^^^^^^ Style/RedundantCondition: Use double pipes `||` instead.

if a.nil?
^^^^^^^^^^^^^^^^^^^ Style/RedundantCondition: Use double pipes `||` instead.
  true
else
  a
end

if wibble.bar?(42)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/RedundantCondition: Use double pipes `||` instead.
  wibble.bar?(42)
else
  wibble.bar?(42)
end

if y
^^^^^^^^^^ Style/RedundantCondition: This condition is not needed.
  y
end
