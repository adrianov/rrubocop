name = name ? name : 'Bozhidar'
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
@iv = @iv ? @iv : 1
^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
$v = $v ? $v : 1
^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
unless @v
^^^^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
  @v = 1
end
name = 'Bozhidar' unless name
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
foo = 1 unless foo
^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
x = x ? x : (y ? y : z)
^^^^^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
x = if x
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/OrAssignment: Use the double pipe equals operator `||=` instead.
      x
    else
      'v'
    end
