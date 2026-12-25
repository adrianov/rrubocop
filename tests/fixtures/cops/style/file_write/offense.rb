File.open(filename, 'w').write(content)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileWrite: Use `File.write`.
File.open(filename, 'w') { |f| f.write(content) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileWrite: Use `File.write`.
File.open(filename, 'wb') { |f| f.write(content) }
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileWrite: Use `File.binwrite`.
File.open(filename, 'w+t').write(content)
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileWrite: Use `File.write`.
File.open(filename, 'w') do |f|
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/FileWrite: Use `File.write`.
  f.write(content)
end
