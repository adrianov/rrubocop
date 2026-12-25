File.open(filename).read
^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
File.open(filename, &:read)
^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
File.open(filename) { |f| f.read }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
File.open(filename, 'r').read
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
File.open(filename, 'rb').read
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.binread`.
File.open(filename, 'rb') { |f| f.read }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.binread`.
File.open(filename, 'r+t').read
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
::File.open(filename).read
^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileRead: Use `File.read`.
